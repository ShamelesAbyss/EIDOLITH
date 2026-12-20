// SPDX-License-Identifier: Apache-2.0
#include "worldforge_material.hpp"

#include <vulkan/vulkan.h>

#include <charconv>
#include <cstring>
#include <fstream>
#include <iostream>
#include <stdexcept>
#include <string_view>
#include <vector>

namespace material = eidolith::worldforge_material;
namespace {
template <typename T> T info(VkStructureType type) {
    T out{};
    out.sType = type;
    return out;
}

void check(VkResult result, const char* operation) {
    if (result != VK_SUCCESS) {
        throw std::runtime_error(std::string(operation) + ": " + std::to_string(result));
    }
}

std::uint32_t dimension(std::string_view value) {
    std::uint32_t dim = 0;
    const auto result = std::from_chars(value.data(), value.data() + value.size(), dim);
    if (result.ec != std::errc{} || result.ptr != value.data() + value.size()
        || dim == 0 || dim > material::kMaximumSide) {
        throw std::runtime_error("invalid dimension (expected a decimal integer in 1..256)");
    }
    return dim;
}

std::ifstream input(const char* path) {
    std::ifstream file(path, std::ios::binary | std::ios::ate);
    if (!file) throw std::runtime_error(std::string("cannot open ") + path);
    return file;
}

std::vector<std::uint8_t> readPlane(const char* path, std::uint32_t w, std::uint32_t h) {
    auto file = input(path);
    const auto bytes = material::byteCount(w, h);
    if (file.tellg() != static_cast<std::streamoff>(bytes)) {
        throw std::runtime_error("wrong input plane byte count");
    }
    std::vector<std::uint8_t> data(bytes);
    file.seekg(0);
    if (!file.read(reinterpret_cast<char*>(data.data()), static_cast<std::streamsize>(bytes))
        || file.peek() != std::ifstream::traits_type::eof()
        || !material::validPlane(data.data(), data.size(), w, h)) {
        throw std::runtime_error("failed to read material plane or a class is unsupported");
    }
    return data;
}

std::vector<std::uint32_t> readSpirv(const char* path) {
    auto file = input(path);
    const std::streamoff bytes = file.tellg();
    if (bytes < 20 || bytes > 1024 * 1024 || bytes % 4 != 0) {
        throw std::runtime_error("wrong SPIR-V byte count");
    }
    std::vector<std::uint32_t> words(static_cast<std::size_t>(bytes) / 4);
    file.seekg(0);
    if (!file.read(reinterpret_cast<char*>(words.data()), bytes)
        || file.peek() != std::ifstream::traits_type::eof()
        || words.front() != 0x07230203u) throw std::runtime_error("invalid SPIR-V");
    return words;
}

struct Buffer {
    VkBuffer buffer = VK_NULL_HANDLE;
    VkDeviceMemory memory = VK_NULL_HANDLE;
    void* mapped = nullptr;
    bool coherent = false;
};

struct Compute {
    Compute() = default;
    Compute(const Compute&) = delete;
    Compute& operator=(const Compute&) = delete;

    VkInstance instance = VK_NULL_HANDLE;
    VkDevice device = VK_NULL_HANDLE;
    VkPhysicalDevice physical = VK_NULL_HANDLE;
    VkPhysicalDeviceProperties properties{};
    VkPhysicalDeviceMemoryProperties memory_properties{};
    VkQueue queue = VK_NULL_HANDLE;
    std::uint32_t queue_family = 0;
    VkDescriptorSetLayout descriptors = VK_NULL_HANDLE;
    VkPipelineLayout pipeline_layout = VK_NULL_HANDLE;
    VkPipeline pipeline = VK_NULL_HANDLE;
    VkShaderModule shader = VK_NULL_HANDLE;
    VkDescriptorPool descriptor_pool = VK_NULL_HANDLE;
    VkCommandPool command_pool = VK_NULL_HANDLE;
    VkFence fence = VK_NULL_HANDLE;
    Buffer source{}, result{};
    bool submitted = false;

    ~Compute() {
        if (device) {
            if (submitted) (void)vkDeviceWaitIdle(device);
            if (fence) vkDestroyFence(device, fence, nullptr);
            if (command_pool) vkDestroyCommandPool(device, command_pool, nullptr);
            if (descriptor_pool) vkDestroyDescriptorPool(device, descriptor_pool, nullptr);
            if (pipeline) vkDestroyPipeline(device, pipeline, nullptr);
            if (shader) vkDestroyShaderModule(device, shader, nullptr);
            if (pipeline_layout) vkDestroyPipelineLayout(device, pipeline_layout, nullptr);
            if (descriptors) vkDestroyDescriptorSetLayout(device, descriptors, nullptr);
            for (Buffer* buffer : {&source, &result}) {
                if (buffer->mapped) vkUnmapMemory(device, buffer->memory);
                if (buffer->buffer) vkDestroyBuffer(device, buffer->buffer, nullptr);
                if (buffer->memory) vkFreeMemory(device, buffer->memory, nullptr);
            }
            vkDestroyDevice(device, nullptr);
        }
        if (instance) vkDestroyInstance(instance, nullptr);
    }

    void connect(VkDeviceSize bytes, std::uint32_t groups) {
        auto app = info<VkApplicationInfo>(VK_STRUCTURE_TYPE_APPLICATION_INFO);
        app.pApplicationName = "EIDOLITH WorldForge material parity";
        app.apiVersion = VK_API_VERSION_1_1;
        auto create = info<VkInstanceCreateInfo>(VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO);
        create.pApplicationInfo = &app;
        check(vkCreateInstance(&create, nullptr, &instance), "vkCreateInstance");
        std::uint32_t count = 0;
        check(vkEnumeratePhysicalDevices(instance, &count, nullptr), "count Vulkan devices");
        std::vector<VkPhysicalDevice> devices(count);
        check(vkEnumeratePhysicalDevices(instance, &count, devices.data()), "list Vulkan devices");
        // This fixture is software-only. Do not present hardware dispatch as CPU-ICD evidence.
        for (VkPhysicalDevice candidate : devices) {
            VkPhysicalDeviceProperties p{};
            vkGetPhysicalDeviceProperties(candidate, &p);
            if (p.deviceType != VK_PHYSICAL_DEVICE_TYPE_CPU || p.apiVersion < VK_API_VERSION_1_1
                || p.limits.maxStorageBufferRange < bytes || p.limits.maxComputeWorkGroupCount[0] < groups
                || p.limits.maxComputeWorkGroupSize[0] < material::kWorkgroupSize
                || p.limits.maxComputeWorkGroupInvocations < material::kWorkgroupSize) continue;
            std::uint32_t queues = 0;
            vkGetPhysicalDeviceQueueFamilyProperties(candidate, &queues, nullptr);
            std::vector<VkQueueFamilyProperties> families(queues);
            vkGetPhysicalDeviceQueueFamilyProperties(candidate, &queues, families.data());
            for (std::uint32_t i = 0; i < queues; ++i) {
                if (families[i].queueCount && (families[i].queueFlags & VK_QUEUE_COMPUTE_BIT)) {
                    physical = candidate;
                    properties = p;
                    queue_family = i;
                    break;
                }
            }
            if (physical) break;
        }
        if (!physical) throw std::runtime_error("Vulkan 1.1 CPU compute ICD unavailable (use Mesa lavapipe)");
        vkGetPhysicalDeviceMemoryProperties(physical, &memory_properties);
        const float priority = 1.0f;
        auto qi = info<VkDeviceQueueCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO);
        qi.queueFamilyIndex = queue_family;
        qi.queueCount = 1;
        qi.pQueuePriorities = &priority;
        auto di = info<VkDeviceCreateInfo>(VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO);
        di.queueCreateInfoCount = 1;
        di.pQueueCreateInfos = &qi;
        check(vkCreateDevice(physical, &di, nullptr, &device), "vkCreateDevice");
        vkGetDeviceQueue(device, queue_family, 0, &queue);
    }

    void allocate(Buffer& out, VkDeviceSize bytes) {
        auto bi = info<VkBufferCreateInfo>(VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO);
        bi.size = bytes;
        bi.usage = VK_BUFFER_USAGE_STORAGE_BUFFER_BIT;
        bi.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
        check(vkCreateBuffer(device, &bi, nullptr, &out.buffer), "vkCreateBuffer");
        VkMemoryRequirements memory{};
        vkGetBufferMemoryRequirements(device, out.buffer, &memory);
        std::uint32_t selected = memory_properties.memoryTypeCount;
        for (std::uint32_t i = 0; i < memory_properties.memoryTypeCount; ++i) {
            const auto flags = memory_properties.memoryTypes[i].propertyFlags;
            if (!(memory.memoryTypeBits & (1u << i)) || !(flags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)) continue;
            selected = i;
            out.coherent = (flags & VK_MEMORY_PROPERTY_HOST_COHERENT_BIT) != 0;
            if (out.coherent) break;
        }
        if (selected >= memory_properties.memoryTypeCount) {
            throw std::runtime_error("CPU-visible storage buffer memory unavailable");
        }
        auto ai = info<VkMemoryAllocateInfo>(VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO);
        ai.allocationSize = memory.size;
        ai.memoryTypeIndex = selected;
        check(vkAllocateMemory(device, &ai, nullptr, &out.memory), "vkAllocateMemory");
        check(vkBindBufferMemory(device, out.buffer, out.memory, 0), "vkBindBufferMemory");
        check(vkMapMemory(device, out.memory, 0, VK_WHOLE_SIZE, 0, &out.mapped), "vkMapMemory");
    }

    void syncMemory(const Buffer& b, bool read) {
        if (b.coherent) return;
        auto range = info<VkMappedMemoryRange>(VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE);
        range.memory = b.memory;
        range.size = VK_WHOLE_SIZE;
        if (read) check(vkInvalidateMappedMemoryRanges(device, 1, &range), "invalidate");
        else check(vkFlushMappedMemoryRanges(device, 1, &range), "flush");
    }

    void makePipeline(const std::vector<std::uint32_t>& spirv) {
        std::array<VkDescriptorSetLayoutBinding, 2> bindings{};
        for (std::uint32_t i = 0; i < bindings.size(); ++i) {
            bindings[i] = {i, VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 1, VK_SHADER_STAGE_COMPUTE_BIT, nullptr};
        }
        auto li = info<VkDescriptorSetLayoutCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO);
        li.bindingCount = static_cast<std::uint32_t>(bindings.size());
        li.pBindings = bindings.data();
        check(vkCreateDescriptorSetLayout(device, &li, nullptr, &descriptors), "descriptor layout");
        const VkPushConstantRange push{VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(std::uint32_t)};
        auto pli = info<VkPipelineLayoutCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO);
        pli.setLayoutCount = 1;
        pli.pSetLayouts = &descriptors;
        pli.pushConstantRangeCount = 1;
        pli.pPushConstantRanges = &push;
        check(vkCreatePipelineLayout(device, &pli, nullptr, &pipeline_layout), "pipeline layout");
        auto si = info<VkShaderModuleCreateInfo>(VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO);
        si.codeSize = spirv.size() * sizeof(std::uint32_t);
        si.pCode = spirv.data();
        check(vkCreateShaderModule(device, &si, nullptr, &shader), "shader module");
        auto pi = info<VkComputePipelineCreateInfo>(VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO);
        pi.stage = info<VkPipelineShaderStageCreateInfo>(VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO);
        pi.stage.stage = VK_SHADER_STAGE_COMPUTE_BIT;
        pi.stage.module = shader;
        pi.stage.pName = "main";
        pi.layout = pipeline_layout;
        check(vkCreateComputePipelines(device, VK_NULL_HANDLE, 1, &pi, nullptr, &pipeline), "compute pipeline");
    }

    VkDescriptorSet bind(VkDeviceSize bytes) {
        const VkDescriptorPoolSize size{VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 2};
        auto pi = info<VkDescriptorPoolCreateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO);
        pi.maxSets = 1;
        pi.poolSizeCount = 1;
        pi.pPoolSizes = &size;
        check(vkCreateDescriptorPool(device, &pi, nullptr, &descriptor_pool), "descriptor pool");
        auto ai = info<VkDescriptorSetAllocateInfo>(VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO);
        ai.descriptorPool = descriptor_pool;
        ai.descriptorSetCount = 1;
        ai.pSetLayouts = &descriptors;
        VkDescriptorSet set = VK_NULL_HANDLE;
        check(vkAllocateDescriptorSets(device, &ai, &set), "descriptor set");
        const std::array<VkDescriptorBufferInfo, 2> buffers{{
            {source.buffer, 0, bytes}, {result.buffer, 0, bytes},
        }};
        std::array<VkWriteDescriptorSet, 2> writes{};
        for (std::uint32_t i = 0; i < writes.size(); ++i) {
            auto& write = writes[i];
            write = info<VkWriteDescriptorSet>(VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET);
            write.dstSet = set;
            write.dstBinding = i;
            write.descriptorCount = 1;
            write.descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
            write.pBufferInfo = &buffers[i];
        }
        vkUpdateDescriptorSets(device, static_cast<std::uint32_t>(writes.size()), writes.data(), 0, nullptr);
        return set;
    }

    const std::uint8_t* run(const std::vector<std::uint8_t>& plane,
                            const std::vector<std::uint32_t>& spirv) {
        const auto cells = static_cast<std::uint32_t>(plane.size() / material::kCellBytes);
        const auto groups = (cells + material::kWorkgroupSize - 1) / material::kWorkgroupSize;
        connect(plane.size(), groups);
        allocate(source, plane.size());
        allocate(result, plane.size());
        std::memcpy(source.mapped, plane.data(), plane.size());
        std::memset(result.mapped, 0, plane.size());
        syncMemory(source, false);
        syncMemory(result, false);
        makePipeline(spirv);
        const auto set = bind(plane.size());

        auto pi = info<VkCommandPoolCreateInfo>(VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO);
        pi.queueFamilyIndex = queue_family;
        check(vkCreateCommandPool(device, &pi, nullptr, &command_pool), "command pool");
        auto ai = info<VkCommandBufferAllocateInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO);
        ai.commandPool = command_pool;
        ai.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        ai.commandBufferCount = 1;
        VkCommandBuffer command = VK_NULL_HANDLE;
        check(vkAllocateCommandBuffers(device, &ai, &command), "command buffer");
        auto bi = info<VkCommandBufferBeginInfo>(VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO);
        bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
        check(vkBeginCommandBuffer(command, &bi), "begin command");
        vkCmdBindPipeline(command, VK_PIPELINE_BIND_POINT_COMPUTE, pipeline);
        vkCmdBindDescriptorSets(command, VK_PIPELINE_BIND_POINT_COMPUTE, pipeline_layout, 0, 1, &set, 0, nullptr);
        vkCmdPushConstants(command, pipeline_layout, VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(cells), &cells);
        vkCmdDispatch(command, groups, 1, 1);
        auto barrier = info<VkMemoryBarrier>(VK_STRUCTURE_TYPE_MEMORY_BARRIER);
        barrier.srcAccessMask = VK_ACCESS_SHADER_WRITE_BIT;
        barrier.dstAccessMask = VK_ACCESS_HOST_READ_BIT;
        vkCmdPipelineBarrier(command, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT,
                            VK_PIPELINE_STAGE_HOST_BIT, 0, 1, &barrier, 0, nullptr, 0, nullptr);
        check(vkEndCommandBuffer(command), "end command");
        auto fi = info<VkFenceCreateInfo>(VK_STRUCTURE_TYPE_FENCE_CREATE_INFO);
        check(vkCreateFence(device, &fi, nullptr, &fence), "fence");
        auto submit = info<VkSubmitInfo>(VK_STRUCTURE_TYPE_SUBMIT_INFO);
        submit.commandBufferCount = 1;
        submit.pCommandBuffers = &command;
        check(vkQueueSubmit(queue, 1, &submit, fence), "submit");
        submitted = true;
        check(vkWaitForFences(device, 1, &fence, VK_TRUE, 15'000'000'000ull), "wait");
        submitted = false;
        syncMemory(result, true);
        return static_cast<const std::uint8_t*>(result.mapped);
    }
};
} // namespace

int main(int argc, char** argv) {
    try {
        if (argc != 6) {
            throw std::runtime_error("usage: worldforge_material_host WIDTH HEIGHT INPUT.rgba SHADER.spv OUTPUT.ppm");
        }
        const auto w = dimension(argv[1]), h = dimension(argv[2]);
        const auto plane = readPlane(argv[3], w, h);
        const auto shader = readSpirv(argv[4]);
        Compute worker;
        const auto* gpu = worker.run(plane, shader);
        for (std::size_t i = 0; i < plane.size(); i += material::kCellBytes) {
            const auto expected = material::shade(plane.data() + i);
            if (!std::equal(expected.begin(), expected.end(), gpu + i)) {
                throw std::runtime_error("CPU/Vulkan RGBA mismatch at cell " +
                                         std::to_string(i / material::kCellBytes));
            }
        }
        std::ofstream output(argv[5], std::ios::binary);
        output << "P6\n" << w << ' ' << h << "\n255\n";
        for (std::size_t i = 0; i < plane.size(); i += material::kCellBytes) {
            output.write(reinterpret_cast<const char*>(gpu + i), 3);
        }
        output.close();
        if (!output) throw std::runtime_error("failed to write PPM");
        std::cout << "WORLDFORGE_MATERIAL_CPU_VULKAN_PASS w=" << w << " h=" << h
                  << " rgba_bytes=" << plane.size() << " device=" << worker.properties.deviceName << '\n';
        return 0;
    } catch (const std::exception& error) {
        std::cerr << "WorldForge material pass: " << error.what() << '\n';
        return 1;
    }
}
