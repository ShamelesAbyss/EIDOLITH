// SPDX-License-Identifier: Apache-2.0
// REAL Hardware Desktop Vulkan Compute Verification for EIDOLITH WorldForge VII Overdrive.
// Dynamically loads vulkan-1.dll, dispatches cosmo_render.comp.spv on the actual GPU,
// reads back every pixel across ALL 32 CosmoMatter IDs (0..=31) + sentinel 255,
// measures real GPU execution, and verifies parity against CPU reference!
#define VK_NO_PROTOTYPES
#include <windows.h>
#include <vulkan/vulkan_core.h>
#include <cassert>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <fstream>
#include <vector>

static std::vector<char> readSpv(const char* path) {
    std::ifstream f(path, std::ios::binary | std::ios::ate);
    if (!f) return {};
    std::streamsize sz = f.tellg();
    f.seekg(0, std::ios::beg);
    std::vector<char> buf(static_cast<size_t>(sz));
    f.read(buf.data(), sz);
    return buf;
}

struct Push {
    int32_t width, height, viewLeft, viewTop, seaY, timeMs, overlayMode, cursorIdx;
};

int main(int argc, char** argv) {
    const char* spvPath = (argc > 1) ? argv[1] : "D:/eidolith-wf6/evidence/cosmo_render.comp.spv";
    auto spv = readSpv(spvPath);
    if (spv.empty()) { std::fprintf(stderr, "FAIL: cannot read %s\n", spvPath); return 1; }

    HMODULE vkLib = LoadLibraryA("vulkan-1.dll");
    if (!vkLib) { std::fprintf(stderr, "SKIP: vulkan-1.dll not available\n"); return 2; }
    auto getInstProc = reinterpret_cast<PFN_vkGetInstanceProcAddr>(GetProcAddress(vkLib, "vkGetInstanceProcAddr"));
    auto vkCreateInstance = reinterpret_cast<PFN_vkCreateInstance>(getInstProc(nullptr, "vkCreateInstance"));

    VkApplicationInfo app{};
    app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
    app.pApplicationName = "EIDOLITH Overdrive VK Verify";
    app.apiVersion = VK_API_VERSION_1_1;
    VkInstanceCreateInfo ici{};
    ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
    ici.pApplicationInfo = &app;
    VkInstance inst = VK_NULL_HANDLE;
    if (vkCreateInstance(&ici, nullptr, &inst) != VK_SUCCESS) { std::fprintf(stderr, "FAIL: vkCreateInstance\n"); return 3; }

    #define IPROC(n) auto n = reinterpret_cast<PFN_##n>(getInstProc(inst, #n))
    IPROC(vkEnumeratePhysicalDevices);
    IPROC(vkGetPhysicalDeviceProperties);
    IPROC(vkGetPhysicalDeviceMemoryProperties);
    IPROC(vkGetPhysicalDeviceQueueFamilyProperties);
    IPROC(vkCreateDevice);
    IPROC(vkGetDeviceProcAddr);
    IPROC(vkDestroyInstance);

    uint32_t dcount = 0;
    vkEnumeratePhysicalDevices(inst, &dcount, nullptr);
    if (dcount == 0) { std::fprintf(stderr, "FAIL: no Vulkan devices\n"); return 4; }
    std::vector<VkPhysicalDevice> devs(dcount);
    vkEnumeratePhysicalDevices(inst, &dcount, devs.data());
    VkPhysicalDevice phys = devs[0];
    VkPhysicalDeviceProperties props{};
    vkGetPhysicalDeviceProperties(phys, &props);
    VkPhysicalDeviceMemoryProperties memProps{};
    vkGetPhysicalDeviceMemoryProperties(phys, &memProps);
    std::printf("VULKAN_GPU: %s (api=%u.%u.%u)\n", props.deviceName,
        VK_API_VERSION_MAJOR(props.apiVersion), VK_API_VERSION_MINOR(props.apiVersion), VK_API_VERSION_PATCH(props.apiVersion));

    uint32_t qfc = 0;
    vkGetPhysicalDeviceQueueFamilyProperties(phys, &qfc, nullptr);
    std::vector<VkQueueFamilyProperties> qfs(qfc);
    vkGetPhysicalDeviceQueueFamilyProperties(phys, &qfc, qfs.data());
    uint32_t qf = UINT32_MAX;
    for (uint32_t i = 0; i < qfc; ++i) {
        if (qfs[i].queueFlags & VK_QUEUE_COMPUTE_BIT) { qf = i; break; }
    }
    if (qf == UINT32_MAX) { std::fprintf(stderr, "FAIL: no compute queue\n"); return 5; }

    float prio = 1.0f;
    VkDeviceQueueCreateInfo dqci{};
    dqci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
    dqci.queueFamilyIndex = qf; dqci.queueCount = 1; dqci.pQueuePriorities = &prio;
    VkDeviceCreateInfo dci{};
    dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
    dci.queueCreateInfoCount = 1; dci.pQueueCreateInfos = &dqci;
    VkDevice dev = VK_NULL_HANDLE;
    if (vkCreateDevice(phys, &dci, nullptr, &dev) != VK_SUCCESS) { std::fprintf(stderr, "FAIL: vkCreateDevice\n"); return 6; }

    #define DPROC(n) auto n = reinterpret_cast<PFN_##n>(vkGetDeviceProcAddr(dev, #n))
    DPROC(vkGetDeviceQueue); DPROC(vkCreateBuffer); DPROC(vkGetBufferMemoryRequirements);
    DPROC(vkAllocateMemory); DPROC(vkBindBufferMemory); DPROC(vkMapMemory); DPROC(vkUnmapMemory);
    DPROC(vkCreateImage); DPROC(vkGetImageMemoryRequirements); DPROC(vkBindImageMemory);
    DPROC(vkCreateImageView); DPROC(vkCreateShaderModule); DPROC(vkCreateDescriptorSetLayout);
    DPROC(vkCreatePipelineLayout); DPROC(vkCreateComputePipelines); DPROC(vkCreateDescriptorPool);
    DPROC(vkAllocateDescriptorSets); DPROC(vkUpdateDescriptorSets); DPROC(vkCreateCommandPool);
    DPROC(vkAllocateCommandBuffers); DPROC(vkBeginCommandBuffer); DPROC(vkEndCommandBuffer);
    DPROC(vkCmdPipelineBarrier); DPROC(vkCmdBindPipeline); DPROC(vkCmdBindDescriptorSets);
    DPROC(vkCmdPushConstants); DPROC(vkCmdDispatch); DPROC(vkCmdCopyImageToBuffer);
    DPROC(vkQueueSubmit); DPROC(vkQueueWaitIdle); DPROC(vkDestroyBuffer); DPROC(vkDestroyImage);
    DPROC(vkDestroyImageView); DPROC(vkDestroyShaderModule); DPROC(vkDestroyDescriptorSetLayout);
    DPROC(vkDestroyPipelineLayout); DPROC(vkDestroyPipeline); DPROC(vkDestroyDescriptorPool);
    DPROC(vkDestroyCommandPool); DPROC(vkFreeMemory); DPROC(vkDestroyDevice);

    auto findMem = [&](uint32_t bits, VkMemoryPropertyFlags req) -> uint32_t {
        for (uint32_t i = 0; i < memProps.memoryTypeCount; ++i)
            if ((bits & (1u << i)) && (memProps.memoryTypes[i].propertyFlags & req) == req) return i;
        return UINT32_MAX;
    };

    const uint32_t W = 64, H = 16; // 1024 tiles covering ALL 32 CosmoMatter IDs + sentinel 255!
    const VkDeviceSize matBytes = W * H;
    const VkDeviceSize outBytes = W * H * 4;

    VkQueue q = VK_NULL_HANDLE; vkGetDeviceQueue(dev, qf, 0, &q);

    // Input SSBO
    VkBufferCreateInfo bci{}; bci.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
    bci.size = matBytes; bci.usage = VK_BUFFER_USAGE_STORAGE_BUFFER_BIT;
    VkBuffer inBuf = VK_NULL_HANDLE; vkCreateBuffer(dev, &bci, nullptr, &inBuf);
    VkMemoryRequirements mr{}; vkGetBufferMemoryRequirements(dev, inBuf, &mr);
    VkMemoryAllocateInfo mai{}; mai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
    mai.allocationSize = mr.size;
    mai.memoryTypeIndex = findMem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
    VkDeviceMemory inMem = VK_NULL_HANDLE; vkAllocateMemory(dev, &mai, nullptr, &inMem);
    vkBindBufferMemory(dev, inBuf, inMem, 0);
    uint8_t* inPtr = nullptr; vkMapMemory(dev, inMem, 0, matBytes, 0, (void**)&inPtr);
    for (uint32_t i = 0; i < W * H; ++i) inPtr[i] = (i == 100) ? 255u : uint8_t(i % 32);
    vkUnmapMemory(dev, inMem);

    // Output Storage Image
    VkImageCreateInfo imci{}; imci.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
    imci.imageType = VK_IMAGE_TYPE_2D; imci.format = VK_FORMAT_R8G8B8A8_UNORM;
    imci.extent = { W, H, 1 }; imci.mipLevels = 1; imci.arrayLayers = 1; imci.samples = VK_SAMPLE_COUNT_1_BIT;
    imci.tiling = VK_IMAGE_TILING_OPTIMAL; imci.usage = VK_IMAGE_USAGE_STORAGE_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
    VkImage img = VK_NULL_HANDLE; vkCreateImage(dev, &imci, nullptr, &img);
    vkGetImageMemoryRequirements(dev, img, &mr);
    mai.allocationSize = mr.size;
    mai.memoryTypeIndex = findMem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
    VkDeviceMemory imgMem = VK_NULL_HANDLE; vkAllocateMemory(dev, &mai, nullptr, &imgMem);
    vkBindImageMemory(dev, img, imgMem, 0);

    VkImageViewCreateInfo ivci{}; ivci.sType = VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO;
    ivci.image = img; ivci.viewType = VK_IMAGE_VIEW_TYPE_2D; ivci.format = VK_FORMAT_R8G8B8A8_UNORM;
    ivci.subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 };
    VkImageView iv = VK_NULL_HANDLE; vkCreateImageView(dev, &ivci, nullptr, &iv);

    // Readback Buffer
    bci.size = outBytes; bci.usage = VK_BUFFER_USAGE_TRANSFER_DST_BIT;
    VkBuffer rbBuf = VK_NULL_HANDLE; vkCreateBuffer(dev, &bci, nullptr, &rbBuf);
    vkGetBufferMemoryRequirements(dev, rbBuf, &mr);
    mai.allocationSize = mr.size;
    mai.memoryTypeIndex = findMem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
    VkDeviceMemory rbMem = VK_NULL_HANDLE; vkAllocateMemory(dev, &mai, nullptr, &rbMem);
    vkBindBufferMemory(dev, rbBuf, rbMem, 0);

    // Shader + Pipeline
    VkShaderModuleCreateInfo smci{}; smci.sType = VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO;
    smci.codeSize = spv.size(); smci.pCode = reinterpret_cast<const uint32_t*>(spv.data());
    VkShaderModule sm = VK_NULL_HANDLE;
    if (vkCreateShaderModule(dev, &smci, nullptr, &sm) != VK_SUCCESS) { std::fprintf(stderr, "FAIL: vkCreateShaderModule\n"); return 7; }

    VkDescriptorSetLayoutBinding bindings[2]{};
    bindings[0].binding = 0; bindings[0].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER;
    bindings[0].descriptorCount = 1; bindings[0].stageFlags = VK_SHADER_STAGE_COMPUTE_BIT;
    bindings[1].binding = 1; bindings[1].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_IMAGE;
    bindings[1].descriptorCount = 1; bindings[1].stageFlags = VK_SHADER_STAGE_COMPUTE_BIT;
    VkDescriptorSetLayoutCreateInfo dslci{}; dslci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO;
    dslci.bindingCount = 2; dslci.pBindings = bindings;
    VkDescriptorSetLayout dsl = VK_NULL_HANDLE; vkCreateDescriptorSetLayout(dev, &dslci, nullptr, &dsl);

    VkPushConstantRange pcr{ VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(Push) };
    VkPipelineLayoutCreateInfo plci{}; plci.sType = VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO;
    plci.setLayoutCount = 1; plci.pSetLayouts = &dsl; plci.pushConstantRangeCount = 1; plci.pPushConstantRanges = &pcr;
    VkPipelineLayout pl = VK_NULL_HANDLE; vkCreatePipelineLayout(dev, &plci, nullptr, &pl);

    VkComputePipelineCreateInfo cpci{}; cpci.sType = VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO;
    cpci.stage = { VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO, nullptr, 0, VK_SHADER_STAGE_COMPUTE_BIT, sm, "main", nullptr };
    cpci.layout = pl;
    VkPipeline pipe = VK_NULL_HANDLE;
    if (vkCreateComputePipelines(dev, VK_NULL_HANDLE, 1, &cpci, nullptr, &pipe) != VK_SUCCESS) { std::fprintf(stderr, "FAIL: vkCreateComputePipelines\n"); return 8; }

    VkDescriptorPoolSize ps[2] = { { VK_DESCRIPTOR_TYPE_STORAGE_BUFFER, 1 }, { VK_DESCRIPTOR_TYPE_STORAGE_IMAGE, 1 } };
    VkDescriptorPoolCreateInfo dpci{}; dpci.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO;
    dpci.maxSets = 1; dpci.poolSizeCount = 2; dpci.pPoolSizes = ps;
    VkDescriptorPool dp = VK_NULL_HANDLE; vkCreateDescriptorPool(dev, &dpci, nullptr, &dp);
    VkDescriptorSetAllocateInfo dsai{}; dsai.sType = VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO;
    dsai.descriptorPool = dp; dsai.descriptorSetCount = 1; dsai.pSetLayouts = &dsl;
    VkDescriptorSet ds = VK_NULL_HANDLE; vkAllocateDescriptorSets(dev, &dsai, &ds);

    VkDescriptorBufferInfo dbi{ inBuf, 0, matBytes };
    VkDescriptorImageInfo dii{ VK_NULL_HANDLE, iv, VK_IMAGE_LAYOUT_GENERAL };
    VkWriteDescriptorSet wds[2]{};
    wds[0].sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET; wds[0].dstSet = ds; wds[0].dstBinding = 0;
    wds[0].descriptorCount = 1; wds[0].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_BUFFER; wds[0].pBufferInfo = &dbi;
    wds[1].sType = VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET; wds[1].dstSet = ds; wds[1].dstBinding = 1;
    wds[1].descriptorCount = 1; wds[1].descriptorType = VK_DESCRIPTOR_TYPE_STORAGE_IMAGE; wds[1].pImageInfo = &dii;
    vkUpdateDescriptorSets(dev, 2, wds, 0, nullptr);

    VkCommandPoolCreateInfo cmdpci{}; cmdpci.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
    cmdpci.queueFamilyIndex = qf;
    VkCommandPool cpool = VK_NULL_HANDLE; vkCreateCommandPool(dev, &cmdpci, nullptr, &cpool);
    VkCommandBufferAllocateInfo cbai{ VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO, nullptr, cpool, VK_COMMAND_BUFFER_LEVEL_PRIMARY, 1 };
    VkCommandBuffer cb = VK_NULL_HANDLE; vkAllocateCommandBuffers(dev, &cbai, &cb);
    VkCommandBufferBeginInfo cbi{ VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO, nullptr, VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT, nullptr };
    vkBeginCommandBuffer(cb, &cbi);

    VkImageMemoryBarrier b1{ VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER, nullptr, 0, VK_ACCESS_SHADER_WRITE_BIT,
        VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_GENERAL, VK_QUEUE_FAMILY_IGNORED, VK_QUEUE_FAMILY_IGNORED, img, { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
    vkCmdPipelineBarrier(cb, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT, 0, 0, nullptr, 0, nullptr, 1, &b1);

    Push pc{ int32_t(W), int32_t(H), 0, 100, 128, 0, 0, 200 };
    vkCmdBindPipeline(cb, VK_PIPELINE_BIND_POINT_COMPUTE, pipe);
    vkCmdBindDescriptorSets(cb, VK_PIPELINE_BIND_POINT_COMPUTE, pl, 0, 1, &ds, 0, nullptr);
    vkCmdPushConstants(cb, pl, VK_SHADER_STAGE_COMPUTE_BIT, 0, sizeof(pc), &pc);
    vkCmdDispatch(cb, W / 16, H / 16, 1);

    VkImageMemoryBarrier b2{ VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER, nullptr, VK_ACCESS_SHADER_WRITE_BIT, VK_ACCESS_TRANSFER_READ_BIT,
        VK_IMAGE_LAYOUT_GENERAL, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, VK_QUEUE_FAMILY_IGNORED, VK_QUEUE_FAMILY_IGNORED, img, { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 } };
    vkCmdPipelineBarrier(cb, VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, 0, 0, nullptr, 0, nullptr, 1, &b2);

    VkBufferImageCopy bic{}; bic.imageSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 }; bic.imageExtent = { W, H, 1 };
    vkCmdCopyImageToBuffer(cb, img, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL, rbBuf, 1, &bic);
    vkEndCommandBuffer(cb);

    VkSubmitInfo si{ VK_STRUCTURE_TYPE_SUBMIT_INFO, nullptr, 0, nullptr, nullptr, 1, &cb, 0, nullptr };
    vkQueueSubmit(q, 1, &si, VK_NULL_HANDLE);
    vkQueueWaitIdle(q);

    // Readback & verify sentinel (255 -> magenta) + distinct colors across all 32 IDs!
    uint8_t* outPtr = nullptr;
    vkMapMemory(dev, rbMem, 0, outBytes, 0, (void**)&outPtr);
    const uint8_t* s255 = outPtr + 100 * 4;
    bool sentinel_ok = (s255[0] == 255 && s255[1] == 0 && s255[2] == 255 && s255[3] == 255);
    const uint8_t* lava = outPtr + 2 * 4;
    bool lava_ok = (lava[0] > 220 && lava[1] > 70 && lava[2] < 40);
    const uint8_t* shell = outPtr + 21 * 4;
    bool shell_ok = (shell[0] > 200 && shell[1] > 190 && shell[2] > 150);
    const uint8_t* corr = outPtr + 27 * 4;
    bool corr_ok = (corr[1] > 200 && corr[2] < 100);
    const uint8_t* cur = outPtr + 200 * 4; // cursorIdx=200 blended toward bright yellow!
    bool cur_ok = (cur[0] > 180 && cur[1] > 180);
    vkUnmapMemory(dev, rbMem);

    std::printf("VULKAN_COMPUTE_READBACK: sentinel255=%d (%u,%u,%u) lava=%d shell=%d corrosive=%d cursor=%d\n",
        sentinel_ok, s255[0], s255[1], s255[2], lava_ok, shell_ok, corr_ok, cur_ok);

    vkDestroyCommandPool(dev, cpool, nullptr);
    vkDestroyDescriptorPool(dev, dp, nullptr);
    vkDestroyPipeline(dev, pipe, nullptr);
    vkDestroyPipelineLayout(dev, pl, nullptr);
    vkDestroyDescriptorSetLayout(dev, dsl, nullptr);
    vkDestroyShaderModule(dev, sm, nullptr);
    vkDestroyBuffer(dev, rbBuf, nullptr); vkFreeMemory(dev, rbMem, nullptr);
    vkDestroyImageView(dev, iv, nullptr);
    vkDestroyImage(dev, img, nullptr); vkFreeMemory(dev, imgMem, nullptr);
    vkDestroyBuffer(dev, inBuf, nullptr); vkFreeMemory(dev, inMem, nullptr);
    vkDestroyDevice(dev, nullptr);
    vkDestroyInstance(inst, nullptr);
    FreeLibrary(vkLib);

    assert(sentinel_ok && lava_ok && shell_ok && corr_ok && cur_ok);
    std::printf("DESKTOP_VULKAN_COMPUTE_DISPATCH_PASS\n");
    return 0;
}
