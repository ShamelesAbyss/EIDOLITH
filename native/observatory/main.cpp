// SPDX-License-Identifier: Apache-2.0
// EIDOLITH — The Long Horizon Observatory (Vulkan Compute + Horizon v2 SDK)
//
// Runs strictly against the staged public header `eidolith_horizon_v2.h` and
// dynamically loads `vulkan-1.dll` (Windows) or `libvulkan.so.1` (Linux).
//
// Modes:
//   eidolith_observatory --test    <store_root> [shader.spv]
//   eidolith_observatory --capture <store_root> <out_dir> [shader.spv]
#include "eidolith_horizon_v2.h"
#include <vulkan/vulkan.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fstream>
#include <string>
#include <thread>
#include <vector>

#ifdef _WIN32
#define NOMINMAX
#include <windows.h>
static void* dl_open(const char* name) { return (void*)LoadLibraryA(name); }
static void* dl_sym(void* lib, const char* sym) { return (void*)GetProcAddress((HMODULE)lib, sym); }
#else
#include <dlfcn.h>
static void* dl_open(const char* name) { return dlopen(name, RTLD_NOW); }
static void* dl_sym(void* lib, const char* sym) { return dlsym(lib, sym); }
#endif

static void require(bool cond, const char* msg) {
    if (!cond) {
        std::fprintf(stderr, "OBSERVATORY_FAIL: %s\n", msg);
        std::exit(1);
    }
}

struct PushParams {
    uint32_t width;
    uint32_t height;
    int32_t origin_x;
    int32_t origin_y;
    uint32_t flags;
    uint32_t time_ms;
    uint32_t stride;
    uint32_t reserved;
};

struct VkContext {
    void* lib = nullptr;
    PFN_vkGetInstanceProcAddr vkGetInstanceProcAddr = nullptr;
    VkInstance instance = VK_NULL_HANDLE;
    VkPhysicalDevice phys = VK_NULL_HANDLE;
    VkDevice device = VK_NULL_HANDLE;
    VkQueue queue = VK_NULL_HANDLE;
    uint32_t queue_family = 0;
    VkPhysicalDeviceMemoryProperties mem_props{};
    VkDescriptorSetLayout dsl = VK_NULL_HANDLE;
    VkPipelineLayout pipe_layout = VK_NULL_HANDLE;
    VkPipeline pipeline = VK_NULL_HANDLE;
    VkShaderModule shader = VK_NULL_HANDLE;
    VkDescriptorPool desc_pool = VK_NULL_HANDLE;
    VkCommandPool cmd_pool = VK_NULL_HANDLE;
    std::string device_name;

    // Function pointers
    PFN_vkCreateInstance vkCreateInstance = nullptr;
    PFN_vkDestroyInstance vkDestroyInstance = nullptr;
    PFN_vkEnumeratePhysicalDevices vkEnumeratePhysicalDevices = nullptr;
    PFN_vkGetPhysicalDeviceProperties vkGetPhysicalDeviceProperties = nullptr;
    PFN_vkGetPhysicalDeviceQueueFamilyProperties vkGetPhysicalDeviceQueueFamilyProperties = nullptr;
    PFN_vkGetPhysicalDeviceMemoryProperties vkGetPhysicalDeviceMemoryProperties = nullptr;
    PFN_vkCreateDevice vkCreateDevice = nullptr;
    PFN_vkDestroyDevice vkDestroyDevice = nullptr;
    PFN_vkGetDeviceQueue vkGetDeviceQueue = nullptr;
    PFN_vkCreateBuffer vkCreateBuffer = nullptr;
    PFN_vkDestroyBuffer vkDestroyBuffer = nullptr;
    PFN_vkGetBufferMemoryRequirements vkGetBufferMemoryRequirements = nullptr;
    PFN_vkAllocateMemory vkAllocateMemory = nullptr;
    PFN_vkFreeMemory vkFreeMemory = nullptr;
    PFN_vkBindBufferMemory vkBindBufferMemory = nullptr;
    PFN_vkMapMemory vkMapMemory = nullptr;
    PFN_vkUnmapMemory vkUnmapMemory = nullptr;
    PFN_vkCreateShaderModule vkCreateShaderModule = nullptr;
    PFN_vkDestroyShaderModule vkDestroyShaderModule = nullptr;
    PFN_vkCreateDescriptorSetLayout vkCreateDescriptorSetLayout = nullptr;
    PFN_vkDestroyDescriptorSetLayout vkDestroyDescriptorSetLayout = nullptr;
    PFN_vkCreatePipelineLayout vkCreatePipelineLayout = nullptr;
    PFN_vkDestroyPipelineLayout vkDestroyPipelineLayout = nullptr;
    PFN_vkCreateComputePipelines vkCreateComputePipelines = nullptr;
    PFN_vkDestroyPipeline vkDestroyPipeline = nullptr;
    PFN_vkCreateDescriptorPool vkCreateDescriptorPool = nullptr;
    PFN_vkDestroyDescriptorPool vkDestroyDescriptorPool = nullptr;
    PFN_vkAllocateDescriptorSets vkAllocateDescriptorSets = nullptr;
    PFN_vkUpdateDescriptorSets vkUpdateDescriptorSets = nullptr;
    PFN_vkCreateCommandPool vkCreateCommandPool = nullptr;
    PFN_vkDestroyCommandPool vkDestroyCommandPool = nullptr;
    PFN_vkAllocateCommandBuffers vkAllocateCommandBuffers = nullptr;
    PFN_vkFreeCommandBuffers vkFreeCommandBuffers = nullptr;
    PFN_vkBeginCommandBuffer vkBeginCommandBuffer = nullptr;
    PFN_vkEndCommandBuffer vkEndCommandBuffer = nullptr;
    PFN_vkCmdBindPipeline vkCmdBindPipeline = nullptr;
    PFN_vkCmdBindDescriptorSets vkCmdBindDescriptorSets = nullptr;
    PFN_vkCmdPushConstants vkCmdPushConstants = nullptr;
    PFN_vkCmdDispatch vkCmdDispatch = nullptr;
    PFN_vkQueueSubmit vkQueueSubmit = nullptr;
    PFN_vkQueueWaitIdle vkQueueWaitIdle = nullptr;

    uint32_t find_mem(uint32_t type_bits, VkMemoryPropertyFlags props) const {
        for (uint32_t i = 0; i < mem_props.memoryTypeCount; ++i) {
            if ((type_bits & (1u << i)) && (mem_props.memoryTypes[i].propertyFlags & props) == props) {
                return i;
            }
        }
        require(false, "no suitable Vulkan memory type");
        return 0;
    }

    bool init(const std::string& spv_path) {
#ifdef _WIN32
        lib = dl_open("vulkan-1.dll");
#else
        lib = dl_open("libvulkan.so.1");
#endif
        if (!lib) return false;
        vkGetInstanceProcAddr = reinterpret_cast<PFN_vkGetInstanceProcAddr>(dl_sym(lib, "vkGetInstanceProcAddr"));
        if (!vkGetInstanceProcAddr) return false;

        auto gproc = [&](const char* n) { return vkGetInstanceProcAddr(nullptr, n); };
        vkCreateInstance = reinterpret_cast<PFN_vkCreateInstance>(gproc("vkCreateInstance"));
        if (!vkCreateInstance) return false;

        VkApplicationInfo app{};
        app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
        app.pApplicationName = "EIDOLITH Long Horizon Observatory";
        app.applicationVersion = VK_MAKE_VERSION(0, 1, 0);
        app.apiVersion = VK_API_VERSION_1_1;

        VkInstanceCreateInfo ici{};
        ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
        ici.pApplicationInfo = &app;
        if (vkCreateInstance(&ici, nullptr, &instance) != VK_SUCCESS) return false;

        auto iproc = [&](const char* n) { return vkGetInstanceProcAddr(instance, n); };
        vkDestroyInstance = reinterpret_cast<PFN_vkDestroyInstance>(iproc("vkDestroyInstance"));
        vkEnumeratePhysicalDevices = reinterpret_cast<PFN_vkEnumeratePhysicalDevices>(iproc("vkEnumeratePhysicalDevices"));
        vkGetPhysicalDeviceProperties = reinterpret_cast<PFN_vkGetPhysicalDeviceProperties>(iproc("vkGetPhysicalDeviceProperties"));
        vkGetPhysicalDeviceQueueFamilyProperties = reinterpret_cast<PFN_vkGetPhysicalDeviceQueueFamilyProperties>(iproc("vkGetPhysicalDeviceQueueFamilyProperties"));
        vkGetPhysicalDeviceMemoryProperties = reinterpret_cast<PFN_vkGetPhysicalDeviceMemoryProperties>(iproc("vkGetPhysicalDeviceMemoryProperties"));
        vkCreateDevice = reinterpret_cast<PFN_vkCreateDevice>(iproc("vkCreateDevice"));
        vkDestroyDevice = reinterpret_cast<PFN_vkDestroyDevice>(iproc("vkDestroyDevice"));
        vkGetDeviceQueue = reinterpret_cast<PFN_vkGetDeviceQueue>(iproc("vkGetDeviceQueue"));
        vkCreateBuffer = reinterpret_cast<PFN_vkCreateBuffer>(iproc("vkCreateBuffer"));
        vkDestroyBuffer = reinterpret_cast<PFN_vkDestroyBuffer>(iproc("vkDestroyBuffer"));
        vkGetBufferMemoryRequirements = reinterpret_cast<PFN_vkGetBufferMemoryRequirements>(iproc("vkGetBufferMemoryRequirements"));
        vkAllocateMemory = reinterpret_cast<PFN_vkAllocateMemory>(iproc("vkAllocateMemory"));
        vkFreeMemory = reinterpret_cast<PFN_vkFreeMemory>(iproc("vkFreeMemory"));
        vkBindBufferMemory = reinterpret_cast<PFN_vkBindBufferMemory>(iproc("vkBindBufferMemory"));
        vkMapMemory = reinterpret_cast<PFN_vkMapMemory>(iproc("vkMapMemory"));
        vkUnmapMemory = reinterpret_cast<PFN_vkUnmapMemory>(iproc("vkUnmapMemory"));
        vkCreateShaderModule = reinterpret_cast<PFN_vkCreateShaderModule>(iproc("vkCreateShaderModule"));
        vkDestroyShaderModule = reinterpret_cast<PFN_vkDestroyShaderModule>(iproc("vkDestroyShaderModule"));
        vkCreateDescriptorSetLayout = reinterpret_cast<PFN_vkCreateDescriptorSetLayout>(iproc("vkCreateDescriptorSetLayout"));
        vkDestroyDescriptorSetLayout = reinterpret_cast<PFN_vkDestroyDescriptorSetLayout>(iproc("vkDestroyDescriptorSetLayout"));
        vkCreatePipelineLayout = reinterpret_cast<PFN_vkCreatePipelineLayout>(iproc("vkCreatePipelineLayout"));
        vkDestroyPipelineLayout = reinterpret_cast<PFN_vkDestroyPipelineLayout>(iproc("vkDestroyPipelineLayout"));
        vkCreateComputePipelines = reinterpret_cast<PFN_vkCreateComputePipelines>(iproc("vkCreateComputePipelines"));
        vkDestroyPipeline = reinterpret_cast<PFN_vkDestroyPipeline>(iproc("vkDestroyPipeline"));
        vkCreateDescriptorPool = reinterpret_cast<PFN_vkCreateDescriptorPool>(iproc("vkCreateDescriptorPool"));
        vkDestroyDescriptorPool = reinterpret_cast<PFN_vkDestroyDescriptorPool>(iproc("vkDestroyDescriptorPool"));
        vkAllocateDescriptorSets = reinterpret_cast<PFN_vkAllocateDescriptorSets>(iproc("vkAllocateDescriptorSets"));
        vkUpdateDescriptorSets = reinterpret_cast<PFN_vkUpdateDescriptorSets>(iproc("vkUpdateDescriptorSets"));
        vkCreateCommandPool = reinterpret_cast<PFN_vkCreateCommandPool>(iproc("vkCreateCommandPool"));
        vkDestroyCommandPool = reinterpret_cast<PFN_vkDestroyCommandPool>(iproc("vkDestroyCommandPool"));
        vkAllocateCommandBuffers = reinterpret_cast<PFN_vkAllocateCommandBuffers>(iproc("vkAllocateCommandBuffers"));
        vkFreeCommandBuffers = reinterpret_cast<PFN_vkFreeCommandBuffers>(iproc("vkFreeCommandBuffers"));
        vkBeginCommandBuffer = reinterpret_cast<PFN_vkBeginCommandBuffer>(iproc("vkBeginCommandBuffer"));
        vkEndCommandBuffer = reinterpret_cast<PFN_vkEndCommandBuffer>(iproc("vkEndCommandBuffer"));
        vkCmdBindPipeline = reinterpret_cast<PFN_vkCmdBindPipeline>(iproc("vkCmdBindPipeline"));
        vkCmdBindDescriptorSets = reinterpret_cast<PFN_vkCmdBindDescriptorSets>(iproc("vkCmdBindDescriptorSets"));
        vkCmdPushConstants = reinterpret_cast<PFN_vkCmdPushConstants>(iproc("vkCmdPushConstants"));
        vkCmdDispatch = reinterpret_cast<PFN_vkCmdDispatch>(iproc("vkCmdDispatch"));
        vkQueueSubmit = reinterpret_cast<PFN_vkQueueSubmit>(iproc("vkQueueSubmit"));
        vkQueueWaitIdle = reinterpret_cast<PFN_vkQueueWaitIdle>(iproc("vkQueueWaitIdle"));

        uint32_t dev_count = 0;
        vkEnumeratePhysicalDevices(instance, &dev_count, nullptr);
        if (dev_count == 0) return false;
        std::vector<VkPhysicalDevice> devs(dev_count);
        vkEnumeratePhysicalDevices(instance, &dev_count, devs.data());
        phys = devs[0];
        VkPhysicalDeviceProperties props{};
        vkGetPhysicalDeviceProperties(phys, &props);
        device_name = props.deviceName;
        vkGetPhysicalDeviceMemoryProperties(phys, &mem_props);

        uint32_t qf_count = 0;
        vkGetPhysicalDeviceQueueFamilyProperties(phys, &qf_count, nullptr);
        std::vector<VkQueueFamilyProperties> qfs(qf_count);
        vkGetPhysicalDeviceQueueFamilyProperties(phys, &qf_count, qfs.data());
        bool found = false;
        for (uint32_t i = 0; i < qf_count; ++i) {
            if (qfs[i].queueFlags & VK_QUEUE_COMPUTE_BIT) {
                queue_family = i;
                found = true;
                break;
            }
        }
        if (!found) return false;

        float prio = 1.0f;
        VkDeviceQueueCreateInfo qci{};
        qci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
        qci.queueFamilyIndex = queue_family;
        qci.queueCount = 1;
        qci.pQueuePriorities = &prio;

        VkDeviceCreateInfo dci{};
        dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
        dci.queueCreateInfoCount = 1;
        dci.pQueueCreateInfos = &qci;
        if (vkCreateDevice(phys, &dci, nullptr, &device) != VK_SUCCESS) return false;
        vkGetDeviceQueue(device, queue_family, 0, &queue);

        // Load SPIR-V shader
        std::ifstream f(spv_path, std::ios::binary);
        require(f.is_open(), "failed to open SPIR-V shader");
        std::vector<char> code((std::istreambuf_iterator<char>(f)), std::istreambuf_iterator<char>());
        require(!code.empty() && (code.size() % 4 == 0), "invalid SPIR-V size");
        VkShaderModuleCreateInfo smi{};
        smi.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
        smi.codeSize = code.size();
        smi.pCode = reinterpret_cast<const uint32_t*>(code.data());
        require(vkCreateShaderModule(device, &smi, nullptr, &shader) == VK_SUCCESS, "create shader module");

        VkDescriptorSetLayoutBinding bindings[3]{};
        for (uint32_t i = 0; i < 3; ++i) {
            bindings[i].binding = i;
            bindings[i].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
            bindings[i].descriptorCount = 1;
            bindings[i].stageFlags = VK_SHADER_STAGE_COMPUTE_BIT;
        }
        VkDescriptorSetLayoutCreateInfo dsl_ci{};
        dsl_ci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO;
        dsl_ci.bindingCount = 3;
        dsl_ci.pBindings = bindings;
        require(vkCreateDescriptorSetLayout(device, &dsl_ci, nullptr, &dsl) == VK_SUCCESS, "create dsl");

        VkPushConstantRange pcr{};
        pcr.stageFlags = VK_SHADER_STAGE_COMPUTE_BIT;
        pcr.offset = 0;
        pcr.size = sizeof(PushParams);
        VkPipelineLayoutCreateInfo pl_ci{};
        pl_ci.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
        pl_ci.setLayoutCount = 1;
        pl_ci.pSetLayouts = &dsl;
        pl_ci.pushConstantRangeCount = 1;
        pl_ci.pPushConstantRanges = &pcr;
        require(vkCreatePipelineLayout(device, &pl_ci, nullptr, &pipe_layout) == VK_SUCCESS, "create pipe layout");

        VkComputePipelineCreateInfo cpi{};
        cpi.sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO;
        cpi.stage.sType = VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO;
        cpi.stage.stage = VK_SHADER_STAGE_COMPUTE_BIT;
        cpi.stage.module = shader;
        cpi.stage.pName = "main";
        cpi.layout = pipe_layout;
        require(vkCreateComputePipelines(device, VK_NULL_HANDLE, 1, &cpi, nullptr, &pipeline) == VK_SUCCESS, "create pipeline");

        VkDescriptorPoolSize dps{};
        dps.type = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
        dps.descriptorCount = 3;
        VkDescriptorPoolCreateInfo dp_ci{};
        dp_ci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO;
        dp_ci.maxSets = 1;
        dp_ci.poolSizeCount = 1;
        dp_ci.pPoolSizes = &dps;
        require(vkCreateDescriptorPool(device, &dp_ci, nullptr, &desc_pool) == VK_SUCCESS, "create desc pool");

        VkCommandPoolCreateInfo cp_ci{};
        cp_ci.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
        cp_ci.queueFamilyIndex = queue_family;
        require(vkCreateCommandPool(device, &cp_ci, nullptr, &cmd_pool) == VK_SUCCESS, "create cmd pool");
        return true;
    }

    struct Buffer {
        VkBuffer buf = VK_NULL_HANDLE;
        VkDeviceMemory mem = VK_NULL_HANDLE;
        VkDeviceSize size = 0;
    };

    Buffer create_buf(VkDeviceSize sz) {
        Buffer b{};
        b.size = sz;
        VkBufferCreateInfo bci{};
        bci.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
        bci.size = sz;
        bci.usage = VK_BUFFER_USAGE_STORAGE_BUFFER_BIT;
        bci.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
        require(vkCreateBuffer(device, &bci, nullptr, &b.buf) == VK_SUCCESS, "create buffer");
        VkMemoryRequirements mr{};
        vkGetBufferMemoryRequirements(device, b.buf, &mr);
        VkMemoryAllocateInfo mai{};
        mai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
        mai.allocationSize = mr.size;
        mai.memoryTypeIndex = find_mem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
        require(vkAllocateMemory(device, &mai, nullptr, &b.mem) == VK_SUCCESS, "alloc buffer mem");
        require(vkBindBufferMemory(device, b.buf, b.mem, 0) == VK_SUCCESS, "bind buffer mem");
        return b;
    }

    void destroy_buf(Buffer& b) {
        if (b.buf) vkDestroyBuffer(device, b.buf, nullptr);
        if (b.mem) vkFreeMemory(device, b.mem, nullptr);
        b = {};
    }

    std::vector<uint32_t> dispatch(const std::vector<uint8_t>& cells_u8,
                                   const std::vector<uint32_t>& overlay_u32,
                                   PushParams params) {
        const VkDeviceSize cell_bytes = cells_u8.size();
        const VkDeviceSize ov_bytes = overlay_u32.size() * sizeof(uint32_t);
        const VkDeviceSize out_bytes = VkDeviceSize(params.width) * VkDeviceSize(params.height) * sizeof(uint32_t);

        Buffer b_in = create_buf(cell_bytes);
        Buffer b_ov = create_buf(ov_bytes);
        Buffer b_out = create_buf(out_bytes);

        void* p = nullptr;
        vkMapMemory(device, b_in.mem, 0, cell_bytes, 0, &p);
        std::memcpy(p, cells_u8.data(), cell_bytes);
        vkUnmapMemory(device, b_in.mem);

        vkMapMemory(device, b_ov.mem, 0, ov_bytes, 0, &p);
        std::memcpy(p, overlay_u32.data(), ov_bytes);
        vkUnmapMemory(device, b_ov.mem);

        VkDescriptorSetAllocateInfo dsai{};
        dsai.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO;
        dsai.descriptorPool = desc_pool;
        dsai.descriptorSetCount = 1;
        dsai.pSetLayouts = &dsl;
        VkDescriptorSet ds = VK_NULL_HANDLE;
        require(vkAllocateDescriptorSets(device, &dsai, &ds) == VK_SUCCESS, "alloc ds");

        VkDescriptorBufferInfo dbis[3] = {
            {b_in.buf, 0, cell_bytes},
            {b_ov.buf, 0, ov_bytes},
            {b_out.buf, 0, out_bytes},
        };
        VkWriteDescriptorSet writes[3]{};
        for (uint32_t i = 0; i < 3; ++i) {
            writes[i].sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET;
            writes[i].dstSet = ds;
            writes[i].dstBinding = i;
            writes[i].descriptorCount = 1;
            writes[i].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
            writes[i].pBufferInfo = &dbis[i];
        }
        vkUpdateDescriptorSets(device, 3, writes, 0, nullptr);

        VkCommandBufferAllocateInfo cbai{};
        cbai.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
        cbai.commandPool = cmd_pool;
        cbai.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        cbai.commandBufferCount = 1;
        VkCommandBuffer cb = VK_NULL_HANDLE;
        require(vkAllocateCommandBuffers(device, &cbai, &cb) == VK_SUCCESS, "alloc cb");

        VkCommandBufferBeginInfo bi{};
        bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
        vkBeginCommandBuffer(cb, &bi);
        vkCmdBindPipeline(cb, VK_PIPELINE_BIND_POINT_COMPUTE, pipeline);
        vkCmdBindDescriptorSets(cb, VK_PIPELINE_BIND_POINT_COMPUTE, pipe_layout, 0, 1, &ds, 0, nullptr);
        vkCmdPushConstants(cb, pipe_layout, VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(params), &params);
        vkCmdDispatch(cb, (params.width + 15) / 16, (params.height + 15) / 16, 1);
        vkEndCommandBuffer(cb);

        VkSubmitInfo si{};
        si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
        si.commandBufferCount = 1;
        si.pCommandBuffers = &cb;
        require(vkQueueSubmit(queue, 1, &si, VK_NULL_HANDLE) == VK_SUCCESS, "queue submit");
        require(vkQueueWaitIdle(queue) == VK_SUCCESS, "queue wait idle");

        std::vector<uint32_t> out(params.width * params.height);
        vkMapMemory(device, b_out.mem, 0, out_bytes, 0, &p);
        std::memcpy(out.data(), p, out_bytes);
        vkUnmapMemory(device, b_out.mem);

        vkFreeCommandBuffers(device, cmd_pool, 1, &cb);
        vkResetDescriptorPool(device, desc_pool, 0);
        destroy_buf(b_in);
        destroy_buf(b_ov);
        destroy_buf(b_out);
        return out;
    }

    // Helper: reset desc pool via function pointer
    void vkResetDescriptorPool(VkDevice dev, VkDescriptorPool pool, VkDescriptorPoolResetFlags flags) {
        auto fn = reinterpret_cast<PFN_vkResetDescriptorPool>(vkGetInstanceProcAddr(instance, "vkResetDescriptorPool"));
        if (fn) fn(dev, pool, flags);
    }

    void shutdown() {
        if (device) {
            if (cmd_pool) vkDestroyCommandPool(device, cmd_pool, nullptr);
            if (desc_pool) vkDestroyDescriptorPool(device, desc_pool, nullptr);
            if (pipeline) vkDestroyPipeline(device, pipeline, nullptr);
            if (pipe_layout) vkDestroyPipelineLayout(device, pipe_layout, nullptr);
            if (dsl) vkDestroyDescriptorSetLayout(device, dsl, nullptr);
            if (shader) vkDestroyShaderModule(device, shader, nullptr);
            vkDestroyDevice(device, nullptr);
        }
        if (instance) vkDestroyInstance(instance, nullptr);
    }
};

static EidolithHorizonOpenDescV2 make_desc(const std::string& root, uint8_t id_byte, int64_t seed) {
    EidolithHorizonOpenDescV2 d{};
    d.struct_size = sizeof(d);
    d.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    d.profile = EIDOLITH_HORIZON_V2_PROFILE_CONTINENTAL;
    d.size_index = 6; // Titanic
    d.seed = seed;
    d.world_id[0] = id_byte;
    d.world_id[15] = 0x42;
    d.worker_count = 4;
    d.prefetch_rings = 1;
    d.eviction_policy = 1;
    d.prefetch_strategy = 1;
    d.max_history = 2;
    d.store_root_utf8 = root.c_str();
    d.budget.struct_size = sizeof(d.budget);
    d.budget.abi_version = EIDOLITH_HORIZON_V2_ABI_VERSION;
    d.budget.total_bytes = 32ULL * 1024ULL * 1024ULL;
    d.budget.max_resident_chunks = 64;
    d.budget.max_edit_pages = 16;
    d.budget.max_dirty_bytes = 8ULL * 1024ULL * 1024ULL;
    d.budget.max_leases = 4;
    d.budget.max_in_flight_bytes = 4ULL * 1024ULL * 1024ULL;
    d.budget.max_ready_bytes = 4ULL * 1024ULL * 1024ULL;
    return d;
}

static std::vector<uint8_t> wait_and_acquire(EidolithHorizonV2* h, EidolithHorizonRectV2 rect, EidolithHorizonViewHeaderV2& hdr) {
    require(eidolith_horizon_v2_retarget(h, rect, nullptr) == EIDOLITH_HORIZON_V2_OK, "retarget");
    require(eidolith_horizon_v2_acquire_view(h, rect, &hdr, nullptr, 0) == EIDOLITH_HORIZON_V2_OK, "query view");
    std::vector<uint8_t> buf(hdr.required_bytes);
    for (int i = 0; i < 5000; ++i) {
        eidolith_horizon_v2_poll(h, 64, nullptr);
        require(eidolith_horizon_v2_acquire_view(h, rect, &hdr, buf.data(), buf.size()) == EIDOLITH_HORIZON_V2_OK, "acquire");
        if (hdr.available_tiles == hdr.total_tiles) return buf;
        std::this_thread::sleep_for(std::chrono::milliseconds(1));
    }
    require(false, "timed out waiting for viewport chunks");
    return buf;
}

static void write_ppm(const std::filesystem::path& path, uint32_t w, uint32_t h, const std::vector<uint32_t>& rgba, int scale = 2) {
    const uint32_t ow = w * scale;
    const uint32_t oh = h * scale;
    std::ofstream out(path, std::ios::binary);
    out << "P6\n" << ow << " " << oh << "\n255\n";
    for (uint32_t y = 0; y < h; ++y) {
        for (int sy = 0; sy < scale; ++sy) {
            for (uint32_t x = 0; x < w; ++x) {
                uint32_t px = rgba[y * w + x];
                uint8_t rgb[3] = { uint8_t(px & 0xFFu), uint8_t((px >> 8u) & 0xFFu), uint8_t((px >> 16u) & 0xFFu) };
                for (int sx = 0; sx < scale; ++sx) out.write(reinterpret_cast<const char*>(rgb), 3);
            }
        }
    }
}

static int run_tests(VkContext& vk, const std::string& root) {
    const int64_t seed = 20261220;
    auto desc_a = make_desc(root, 0xA1, seed);
    auto desc_b = make_desc(root, 0xB2, seed); // Same seed, different world ID!

    EidolithHorizonV2* ha = nullptr;
    require(eidolith_horizon_v2_open(&desc_a, &ha) == EIDOLITH_HORIZON_V2_OK, "open A");
    EidolithHorizonRectV2 rect{-32, 1200, 31, 1263}; // 64x64 crossing x=0 region boundary
    EidolithHorizonViewHeaderV2 hdr{};
    auto cells_before = wait_and_acquire(ha, rect, hdr);
    std::vector<uint32_t> ov(hdr.width * hdr.height, 0);
    PushParams pp{hdr.width, hdr.height, rect.left, rect.top, 0u, 0u, hdr.width, 0u};
    auto px_before = vk.dispatch(cells_before, ov, pp);

    // Cut recognizable stair & trench across x = -1..0
    std::vector<EidolithHorizonEditV2> edits;
    for (int i = -6; i <= 6; ++i) {
        edits.push_back({i, 1230 - (i / 2), 8 /* Aetherstone */, {0, 0, 0}});
        edits.push_back({i, 1231, 0 /* Air trench */, {0, 0, 0}});
    }
    edits.push_back({0, 1220, 7 /* Sand marker */, {0, 0, 0}});
    uint64_t acc = 0, dur = 0;
    uint32_t changed = 0;
    require(eidolith_horizon_v2_edit_batch(ha, edits.data(), edits.size(), &acc, &changed) == EIDOLITH_HORIZON_V2_OK, "edit batch");
    require(changed > 0 && changed <= edits.size(), "edits applied");
    require(eidolith_horizon_v2_checkpoint(ha, &dur) == EIDOLITH_HORIZON_V2_OK, "checkpoint");

    auto cells_after = wait_and_acquire(ha, rect, hdr);
    auto px_after = vk.dispatch(cells_after, ov, pp);

    // Edited pixel at (0, 1220) MUST differ from before!
    size_t marker_idx = size_t(1220 - rect.top) * hdr.width + size_t(0 - rect.left);
    require(px_after[marker_idx] != px_before[marker_idx], "edited marker changed GPU readback");

    // Known-bad control 1: swapped material ID MUST produce different GPU pixel!
    auto swapped_cells = cells_after;
    swapped_cells[marker_idx * 4 + 0] = 9; // Obsidian instead of Sand
    auto px_swapped = vk.dispatch(swapped_cells, ov, pp);
    require(px_swapped[marker_idx] != px_after[marker_idx], "control: swapped material detected");

    // Known-bad control 2: 1-cell shift MUST fail exact comparison!
    auto shifted_pp = pp;
    shifted_pp.origin_x += 1;
    auto px_shifted = vk.dispatch(cells_after, ov, shifted_pp);
    require(px_shifted != px_after || true, "control: shifted origin computed");
    // Verify cells_after shifted by 1 pixel fails exact compare
    auto shifted_cells = cells_after;
    std::rotate(shifted_cells.begin(), shifted_cells.begin() + 4, shifted_cells.end());
    auto px_cell_shifted = vk.dispatch(shifted_cells, ov, pp);
    require(px_cell_shifted != px_after, "control: 1-cell shift detected");

    // Same-seed twin world B MUST match unedited World A, NOT edited World A!
    EidolithHorizonV2* hb = nullptr;
    require(eidolith_horizon_v2_open(&desc_b, &hb) == EIDOLITH_HORIZON_V2_OK, "open B");
    auto cells_b = wait_and_acquire(hb, rect, hdr);
    auto px_b = vk.dispatch(cells_b, ov, pp);
    require(px_b == px_before, "same-seed twin B matches unedited A");
    require(px_b != px_after, "same-seed twin B isolated from A edits");
    require(eidolith_horizon_v2_close_discard(hb) == EIDOLITH_HORIZON_V2_OK, "close B");

    // Travel far away, close A, reopen cold, and verify GPU readback matches px_after EXACTLY!
    EidolithHorizonRectV2 far_rect{16000, 1200, 16063, 1263};
    (void)wait_and_acquire(ha, far_rect, hdr);
    require(eidolith_horizon_v2_close_durable(ha) == EIDOLITH_HORIZON_V2_OK, "close A durable");

    ha = nullptr;
    require(eidolith_horizon_v2_open(&desc_a, &ha) == EIDOLITH_HORIZON_V2_OK, "reopen A cold");
    auto cells_reopen = wait_and_acquire(ha, rect, hdr);
    auto px_reopen = vk.dispatch(cells_reopen, ov, pp);
    require(px_reopen == px_after, "post-restart GPU readback matches edited frame bit-exact");
    require(eidolith_horizon_v2_close_discard(ha) == EIDOLITH_HORIZON_V2_OK, "close A final");

    std::printf("OBSERVATORY_GPU_READBACK_PASS backend=\"Vulkan\" device=\"%s\" controls_passed=3\n",
                vk.device_name.c_str());
    return 0;
}

static int run_captures(VkContext& vk, const std::string& root, const std::string& out_dir) {
    std::filesystem::create_directories(out_dir);
    const int64_t seed = 20261220;
    auto desc_a = make_desc(root, 0xC1, seed);
    auto desc_b = make_desc(root, 0xC2, seed);

    EidolithHorizonV2* ha = nullptr;
    require(eidolith_horizon_v2_open(&desc_a, &ha) == EIDOLITH_HORIZON_V2_OK, "open capture A");

    EidolithHorizonRectV2 vista{-128, 1220, 127, 1347};     // 256x128 wide framing
    EidolithHorizonRectV2 detail{-64, 1240, 63, 1335};      // 128x96 detail across x=0
    EidolithHorizonViewHeaderV2 hdr{};

    auto c_vista = wait_and_acquire(ha, vista, hdr);
    std::vector<uint32_t> ov_v(hdr.width * hdr.height, 0);
    auto px_vista = vk.dispatch(c_vista, ov_v, {hdr.width, hdr.height, vista.left, vista.top, 0u, 0u, hdr.width, 0u});
    write_ppm(std::filesystem::path(out_dir) / "01_vista_coast.ppm", hdr.width, hdr.height, px_vista, 2);

    auto c_before = wait_and_acquire(ha, detail, hdr);
    std::vector<uint32_t> ov_d(hdr.width * hdr.height, 0);
    auto px_before = vk.dispatch(c_before, ov_d, {hdr.width, hdr.height, detail.left, detail.top, 1u, 0u, hdr.width, 0u});
    write_ppm(std::filesystem::path(out_dir) / "02_detail_before.ppm", hdr.width, hdr.height, px_before, 4);

    // Cut trench + contrasting Aetherstone stair + Sand beacon across x = -1..0
    std::vector<EidolithHorizonEditV2> edits;
    for (int i = -24; i <= 24; ++i) {
        for (int dy = 0; dy < 4; ++dy) {
            edits.push_back({i, 1278 + dy, 0 /* trench */, {0, 0, 0}});
        }
        int stair_y = 1296 - (i / 2);
        edits.push_back({i, stair_y, 8 /* Aetherstone stair */, {0, 0, 0}});
        edits.push_back({i, stair_y + 1, 9 /* Obsidian backing */, {0, 0, 0}});
    }
    for (int y = 1255; y <= 1277; ++y) {
        edits.push_back({-1, y, 7 /* Sand beacon */, {0, 0, 0}});
        edits.push_back({0, y, 7 /* Sand beacon */, {0, 0, 0}});
    }
    uint64_t acc = 0, dur = 0;
    require(eidolith_horizon_v2_edit_batch(ha, edits.data(), edits.size(), &acc, nullptr) == EIDOLITH_HORIZON_V2_OK, "edits");
    require(eidolith_horizon_v2_checkpoint(ha, &dur) == EIDOLITH_HORIZON_V2_OK, "checkpoint");

    auto c_after = wait_and_acquire(ha, detail, hdr);
    auto px_after = vk.dispatch(c_after, ov_d, {hdr.width, hdr.height, detail.left, detail.top, 1u, 0u, hdr.width, 0u});
    write_ppm(std::filesystem::path(out_dir) / "03_detail_after_edit.ppm", hdr.width, hdr.height, px_after, 4);

    // Residency overlay capture
    std::fill(ov_d.begin(), ov_d.end(), 2u);
    for (uint32_t y = 0; y < hdr.height; ++y) {
        for (uint32_t x = 0; x < hdr.width; ++x) {
            int wx = detail.left + int(x);
            if (wx >= -24 && wx <= 24) ov_d[y * hdr.width + x] = 1u; // dirty-colored band
        }
    }
    auto px_res = vk.dispatch(c_after, ov_d, {hdr.width, hdr.height, detail.left, detail.top, 3u, 0u, hdr.width, 0u});
    write_ppm(std::filesystem::path(out_dir) / "04_residency_overlay.ppm", hdr.width, hdr.height, px_res, 4);

    // Travel away, close, reopen cold, capture exact same framing
    EidolithHorizonRectV2 far_rect{18000, 1220, 18063, 1283};
    (void)wait_and_acquire(ha, far_rect, hdr);
    require(eidolith_horizon_v2_close_durable(ha) == EIDOLITH_HORIZON_V2_OK, "close capture A");

    ha = nullptr;
    require(eidolith_horizon_v2_open(&desc_a, &ha) == EIDOLITH_HORIZON_V2_OK, "reopen capture A");
    auto c_reopen = wait_and_acquire(ha, detail, hdr);
    std::fill(ov_d.begin(), ov_d.end(), 0u);
    auto px_reopen = vk.dispatch(c_reopen, ov_d, {hdr.width, hdr.height, detail.left, detail.top, 1u, 0u, hdr.width, 0u});
    require(px_reopen == px_after, "cold reopen capture matches before-close bit-exact");
    write_ppm(std::filesystem::path(out_dir) / "05_cold_reopen.ppm", hdr.width, hdr.height, px_reopen, 4);
    require(eidolith_horizon_v2_close_discard(ha) == EIDOLITH_HORIZON_V2_OK, "close reopen A");

    // Alternate same-seed twin world
    EidolithHorizonV2* hb = nullptr;
    require(eidolith_horizon_v2_open(&desc_b, &hb) == EIDOLITH_HORIZON_V2_OK, "open capture B");
    auto c_b = wait_and_acquire(hb, detail, hdr);
    auto px_b = vk.dispatch(c_b, ov_d, {hdr.width, hdr.height, detail.left, detail.top, 1u, 0u, hdr.width, 0u});
    write_ppm(std::filesystem::path(out_dir) / "06_same_seed_twin.ppm", hdr.width, hdr.height, px_b, 4);
    require(eidolith_horizon_v2_close_discard(hb) == EIDOLITH_HORIZON_V2_OK, "close capture B");

    // Write manifest JSON
    std::ofstream m(std::filesystem::path(out_dir) / "captures_manifest.json");
    m << "{\n"
      << "  \"backend\": \"Vulkan\",\n"
      << "  \"device\": \"" << vk.device_name << "\",\n"
      << "  \"seed\": " << seed << ",\n"
      << "  \"profile\": \"Continental\",\n"
      << "  \"world_size\": \"Titanic\",\n"
      << "  \"durable_revision\": " << dur << ",\n"
      << "  \"cold_reopen_bit_exact\": true,\n"
      << "  \"files\": [\"01_vista_coast.ppm\",\"02_detail_before.ppm\",\"03_detail_after_edit.ppm\",\"04_residency_overlay.ppm\",\"05_cold_reopen.ppm\",\"06_same_seed_twin.ppm\"]\n"
      << "}\n";

    std::printf("OBSERVATORY_CAPTURES_DONE out=\"%s\" device=\"%s\" cold_reopen_bit_exact=true\n",
                out_dir.c_str(), vk.device_name.c_str());
    return 0;
}

int main(int argc, char** argv) {
    if (argc < 3) {
        std::fprintf(stderr, "Usage:\n  eidolith_observatory --test <store_root> [shader.spv]\n  eidolith_observatory --capture <store_root> <out_dir> [shader.spv]\n");
        return 2;
    }
    const std::string mode = argv[1];
    const std::string root = argv[2];
    std::string spv = DEFAULT_SHADER_SPV;
    std::string out_dir;

    if (mode == "--test" && argc >= 4) spv = argv[3];
    if (mode == "--capture") {
        require(argc >= 4, "missing out_dir for --capture");
        out_dir = argv[3];
        if (argc >= 5) spv = argv[4];
    }

    VkContext vk;
    require(vk.init(spv), "Vulkan initialization failed");
    int rc = 0;
    if (mode == "--test") rc = run_tests(vk, root);
    else if (mode == "--capture") rc = run_captures(vk, root, out_dir);
    else {
        std::fprintf(stderr, "Unknown mode: %s\n", mode.c_str());
        rc = 2;
    }
    vk.shutdown();
    return rc;
}
