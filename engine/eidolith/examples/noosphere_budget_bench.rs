//! Reproducible isolated release-optimized host benchmark of the exact
//! scheduler and CORTEX modules. No full engine, GPU, or world simulation.
//!
//! From repository root:
//! rustc --edition=2021 -C opt-level=3 -C codegen-units=1 \
//!   engine/eidolith/examples/noosphere_budget_bench.rs -o /tmp/noosphere_budget_bench
//! EIDOLITH_BENCH_COMMIT="$(git rev-parse HEAD)" /tmp/noosphere_budget_bench
//! Timing is deliberately excluded from result digests. Run twice to verify
//! deterministic outputs; new sequential tick streams start at zero each run.

#[allow(dead_code)]
#[path = "../src/agent_budget.rs"]
mod agent_budget;
#[allow(dead_code)]
#[path = "../src/noosphere_neural.rs"]
mod noosphere_neural;

use agent_budget::{AgentMembership, AgentTier, DecisionStep, PopulationScheduler, TierBudget};
use noosphere_neural::{Parameters, RecurrentModel};
use std::{hint::black_box, time::Instant};

const N_BATCHES: usize = 128;
const TICKS_PER_SAMPLE: usize = 64;
const INPUTS: usize = 8;
const HIDDEN: usize = 12;
const OUTPUTS: usize = 4;
const QUOTAS: [usize; 4] = [64, 32, 16, 8];
const POLICY: [TierBudget; 4] = [
    TierBudget { interval: 1, phase: 0, max_decisions: QUOTAS[0] as u32 },
    TierBudget { interval: 4, phase: 1, max_decisions: QUOTAS[1] as u32 },
    TierBudget { interval: 16, phase: 3, max_decisions: QUOTAS[2] as u32 },
    TierBudget { interval: 64, phase: 7, max_decisions: QUOTAS[3] as u32 },
];
const TIERS: [AgentTier; 4] = [AgentTier::Near, AgentTier::Mid, AgentTier::Far, AgentTier::Background];
const EMPTY_STEP: DecisionStep = DecisionStep {
    agent: AgentMembership { id: 0, tier: AgentTier::Near },
    tick: 0,
};

/// Canonical FNV-1a of explicitly ordered little-endian values. Diagnostic
/// only, not a security primitive. No CPU clock or random generator input.
struct Digest(u64);
impl Digest {
    fn new() -> Self { Self(0xcbf2_9ce4_8422_2325) }
    fn u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.0 ^= u64::from(byte);
            self.0 = self.0.wrapping_mul(0x100_0000_01b3);
        }
    }
}

fn make_model() -> RecurrentModel<INPUTS, HIDDEN, OUTPUTS> {
    RecurrentModel::new(1_049_003, Parameters {
        input: std::array::from_fn(|h|std::array::from_fn(|i|((h*107+i*29+h*i*5)%241) as i16-120)),
        recurrent: std::array::from_fn(|h|std::array::from_fn(|i|((h*37+i*53+h*i*3)%137) as i16-68)),
        hidden_bias: std::array::from_fn(|h|((h*11)%37) as i16-18),
        output: std::array::from_fn(|o|std::array::from_fn(|h|((o*51+h*113+o*h*3)%221) as i16-110)),
        output_bias: [-35, 15, 31, -6],
    }).unwrap()
}

fn warmup(s: &mut PopulationScheduler, dummy: &mut [DecisionStep]) {
    for t in 0..TICKS_PER_SAMPLE as u64 {
        let report=s.schedule(t,dummy).unwrap();
        black_box(&dummy[..report.len()]);
    }
}

fn quantile(sorted: &[u128], percent: usize) -> u128 {
    sorted[(sorted.len() * percent + 99) / 100 - 1]
}

fn info(samples: &mut [u128]) -> (u128, u128, u128) {
    samples.sort_unstable();
    (quantile(samples,50),quantile(samples,95),quantile(samples,99))
}

fn emit(name: &str, roster: usize, times: &mut [u128], counts: [usize; 4],
    distinct: usize, digest: Digest) {
    let (p50,p95,p99)=info(times);
    println!("{name},{roster},{N_BATCHES},{TICKS_PER_SAMPLE},{},{},{},{},{},{distinct},{p50},{p95},{p99},{:016x}",
        counts.iter().sum::<usize>(),counts[0],counts[1],counts[2],counts[3],digest.0);
}

fn bench(n: usize) {
    let roster=(0..n).map(|id|AgentMembership{id:id as u64,tier:TIERS[id%4]}).collect::<Vec<_>>();
    let cap=QUOTAS.iter().sum::<usize>();
    let mut scratch=vec![EMPTY_STEP;cap*TICKS_PER_SAMPLE];
    let mut warm=PopulationScheduler::new(POLICY,n,0,&roster).unwrap();
    warmup(&mut warm,&mut scratch[..cap]);
    drop(warm);

    let mut schedule=PopulationScheduler::new(POLICY,n,0,&roster).unwrap();
    let mut slot_counts=[0; TICKS_PER_SAMPLE];
    let mut expected_counts=[0; 4];
    let mut schedule_visits=vec![false;n];
    let mut schedule_times=[0;N_BATCHES];
    let mut schedule_hash=Digest::new();
    let mut all_work=Vec::with_capacity(N_BATCHES*TICKS_PER_SAMPLE*74);
    for (batch,sample) in schedule_times.iter_mut().enumerate() {
        let t=Instant::now();
        for (j,slot) in slot_counts.iter_mut().enumerate() {
            let tick=(batch*TICKS_PER_SAMPLE+j) as u64;
            let report=schedule.schedule(tick,&mut scratch[j*cap..(j+1)*cap]).unwrap();
            *slot=report.len();
        }
        *sample=t.elapsed().as_nanos();
        // No hashing, graph sampling, clock-driven work, or allocation inside timer.
        for (j,&count) in slot_counts.iter().enumerate() {
            for &step in &scratch[j*cap..j*cap+count] {
                let id=step.agent.id as usize;
                let tier=step.agent.tier as usize;
                expected_counts[tier]+=1;
                schedule_visits[id]=true;
                schedule_hash.u64(step.tick);
                schedule_hash.u64(step.agent.id);
                schedule_hash.u64(tier as u64);
                all_work.push(step);
            }
        }
    }
    let per_batch: usize=QUOTAS[0]*64+QUOTAS[1]*16+QUOTAS[2]*4+QUOTAS[3];
    let expected=[QUOTAS[0]*64,QUOTAS[1]*16,QUOTAS[2]*4,QUOTAS[3]].map(|each|each*N_BATCHES);
    assert_eq!(expected_counts,expected);
    assert_eq!(all_work.len(),per_batch*N_BATCHES);
    let unique=schedule_visits.iter().filter(|&&v|v).count();
    emit("schedule",n,&mut schedule_times,expected_counts,unique,schedule_hash);

    let model=make_model();
    let mut brain=vec![model.zero_state();n];
    let sensors=(0..n).map(|id| {
        let obs=std::array::from_fn(|i|((id*29+i*111+id*i*3)%513) as i16-256);
        let mask=std::array::from_fn(|j|j!=id%OUTPUTS);
        (obs,mask)
    }).collect::<Vec<_>>();
    let mut inference_times=[0;N_BATCHES];
    let mut outcomes=vec![(0usize,[0;OUTPUTS]);per_batch];
    // Cache/code warm-up is separate and uses a different state.
    let mut warm_state=model.zero_state();
    for i in 0..512 {
        let (obs,mask)=&sensors[i%n];
        black_box(model.advance(&mut warm_state,obs,mask).unwrap());
    }
    let mut inference_hash=Digest::new();
    for (batch,steps) in all_work.chunks_exact(per_batch).enumerate() {
        let t=Instant::now();
        for (k,step) in steps.iter().enumerate() {
            let id=step.agent.id as usize;
            let (obs,mask)=&sensors[id];
            let result=model.advance(&mut brain[id],obs,mask).unwrap();
            outcomes[k]=(result.selected,result.scores);
        }
        inference_times[batch]=t.elapsed().as_nanos();
        for (step,&(selected,scores)) in steps.iter().zip(&outcomes) {
            inference_hash.u64(step.agent.id);
            inference_hash.u64(step.tick);
            inference_hash.u64(selected as u64);
            for score in scores { inference_hash.u64(score as i64 as u64); }
        }
    }
    let mut actual=0u64;
    let mut count_distinct=0;
    for (id, state) in brain.iter().enumerate() {
        let v=state.values();
        actual+=v.completed_steps;
        count_distinct+=usize::from(v.completed_steps>0);
        inference_hash.u64(id as u64);
        inference_hash.u64(v.completed_steps);
        for hidden in v.hidden { inference_hash.u64(hidden as i64 as u64); }
    }
    assert_eq!(actual,all_work.len() as u64);
    assert_eq!(count_distinct,unique);
    emit("cortex",n,&mut inference_times,expected_counts,count_distinct,inference_hash);
}

fn main() {
    println!("# commit {}",std::env::var("EIDOLITH_BENCH_COMMIT").unwrap_or_else(|_|"unrecorded".into()));
    println!("# arch={} logical_parallelism={:?} model=Q8_8x12x4",std::env::consts::ARCH,std::thread::available_parallelism());
    println!("# one caller thread; timing is nanoseconds per 64 simulation ticks' scheduled work; no graphics/physics/wall-clock simulation");
    println!("stage,roster,batches,ticks_per_batch,decision_visits,near,mid,far,background,distinct_agents,p50_ns,p95_ns,p99_ns,work_checksum_fnv64");
    for n in [1_000,10_000,100_000] { bench(n); }
}
