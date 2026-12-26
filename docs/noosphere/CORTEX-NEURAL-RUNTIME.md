# CORTEX — Native Adaptive Neural Computation Runtime

Module: `engine/eidolith/src/cortex.rs` (complements fixed-point Q8.8 `noosphere_neural.rs` and tabular bias overlay `noosphere_learning.rs`).

## Architecture
- **Shared Immutable Templates (`CompiledTemplate`)**: Flat CSR representation (`ih_row_ptr/src/base_w`, optional `hh_*`, `ho_*`, biases) compiled once from validated `NetworkDescriptor`.
- **Contiguous Per-Agent Slabs**: `obs_buf`, `hidden_state`, `prev_hidden_state`, `out_buf`, and optional `weight_deltas` + `eligibility` (omitted in frozen-only mode to keep `10,000`–`20,000`-agent `32n` recurrent memory at **632 B/agent**).
- **Handles**: Generation-checked `TemplateHandle` and `AgentHandle` tagged with `world_id` reject stale or cross-world access.
- **Bounds**: `MAX_INPUTS = 128`, `MAX_HIDDEN = 512`, `MAX_OUTPUTS = 64`, `MAX_EDGES = 8,192`, `MAX_ABS_WEIGHT = 8.0`, `MAX_ABS_INPUT = 16.0`, `MAX_ABS_REWARD = 1.0`.
- **Activations**: `Tanh`, `Relu`, `HardTanh`, `Sigmoid`, `ClampedLinear` (all pre-clamped to `[-16.0, 16.0]`, NaN/Inf rejected upfront).

## Six-Stage Lifecycle
1. `observe_snapshot` — validates finite bounded sensory inputs.
2. `infer_single` / `infer_explored` / `infer_batch_budgeted` / `infer_batch_parallel` — ordered `f32` CSR accumulation (bit-identical between `Dense` and equivalent `SparseCsr`, and across `1/2/4/8` threads).
3. `propose_action` — masked argmax (lowest index breaks ties). `infer_explored` adds deterministic seed/tick-keyed epsilon exploration over legal masked actions without mutating world state. Never mutates world state directly.
4. Host validation & commit (external to engine).
5. `record_outcome` — binds the **host-executed action** (`executed_action`, not merely proposed) and bounded reward in `[-1.0, 1.0]`.
6. `apply_learning_budgeted` — bounded **masked-softmax three-factor policy-gradient eligibility-trace** update with:
   - Running EMA `reward_baseline` (advantage `reward - reward_baseline`) to suppress false reinforcement from uniform positive/negative rewards.
   - Local back-projected hidden credit along active `ho` connections.
   - Explicit trace decay, weight decay, weight-delta clamping, deadzone, and per-tick `max_updates_per_tick` cursor (`learn_cursor`).

## Persistence of Learner State (`BRN1`)
`AgentBrainSnapshot` persists `reward_baseline`, `has_baseline`, `learn_cursor`, and `last_available_mask` alongside `hidden_state`, `prev_hidden_state`, `weight_deltas`, and `eligibility`. `mnemosyne` encodes/decodes these fields backward-compatibly in `BRN1`, guaranteeing bit-exact mid-learning cold-reopen continuation (verified in `six_system_integrated_cold_reopen_continues_identically`).

## Distinction from Biological Neurons
`neuron_count()` reports computational units (`hidden_count + output_count`), strictly distinct from `edge_count()`, `trainable_param_count()`, and `estimated_mac_ops()`.
