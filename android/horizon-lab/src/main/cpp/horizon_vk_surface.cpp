// SPDX-License-Identifier: Apache-2.0
// Direct Vulkan presenter hardened for Android foldables (Pixel 10 Pro Fold / PowerVR DXT).
//
// Root-cause fix for the v0.2.0 9,456/9,456 swapchain recreation defect:
//   1. Previously, `preTransform` was forced to `VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR`
//      even when SurfaceFlinger reported a rotated `currentTransform` (ROTATE_90/270),
//      causing `vkQueuePresentKHR` to return `VK_SUBOPTIMAL_KHR` every frame.
//   2. Previously, `VK_SUBOPTIMAL_KHR` unconditionally set `need_recreate = true`,
//      forcing a full swapchain rebuild on 100% of presented frames.
//
// Now:
//   - Matches `caps.currentTransform` directly when it is a supported 0/90/180/270
//     cardinal rotation and pre-rotates the staging image cleanly on upload so the
//     presented image stays upright with native `VK_SUCCESS` presents.
//   - NEVER enters a recreate loop on `VK_SUBOPTIMAL_KHR` when the surface extent
//     and transform still match the active swapchain.
//   - Tracks `suboptimal_presents`, `out_of_date_count`, `pre_transform`, and
//     `current_transform` separately for transparent physical-device diagnostics.
#include "horizon_vk_surface.hpp"

#define VK_USE_PLATFORM_ANDROID_KHR
#include <android/log.h>
#include <vulkan/vulkan.h>

#include <algorithm>
#include <chrono>
#include <cstring>
#include <vector>

#define LOGI(...) __android_log_print(ANDROID_LOG_INFO, "HorizonVk", __VA_ARGS__)
#define LOGE(...) __android_log_print(ANDROID_LOG_ERROR, "HorizonVk", __VA_ARGS__)

static bool isCardinalTransform(VkSurfaceTransformFlagBitsKHR t) {
    return t == VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR
        || t == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR
        || t == VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR
        || t == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR;
}

static bool swapsAxes(VkSurfaceTransformFlagBitsKHR t) {
    return t == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR
        || t == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR;
}

struct HorizonVkSurface::Impl {
    VkInstance instance = VK_NULL_HANDLE;
    VkPhysicalDevice phys = VK_NULL_HANDLE;
    VkDevice device = VK_NULL_HANDLE;
    VkQueue queue = VK_NULL_HANDLE;
    uint32_t queue_family = 0;
    VkPhysicalDeviceMemoryProperties mem_props{};
    VkPhysicalDeviceProperties dev_props{};
    float timestamp_period_ns = 0.0f;
    bool timestamp_supported = false;

    VkSurfaceKHR surface = VK_NULL_HANDLE;
    ANativeWindow* window = nullptr;
    VkSwapchainKHR swapchain = VK_NULL_HANDLE;
    VkFormat swap_format = VK_FORMAT_R8G8B8A8_UNORM;
    VkExtent2D swap_extent{0, 0};
    VkSurfaceTransformFlagBitsKHR swap_pre_transform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
    VkSurfaceTransformFlagBitsKHR last_current_transform = VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR;
    std::vector<VkImage> swap_images;

    VkCommandPool cmd_pool = VK_NULL_HANDLE;
    VkCommandBuffer cmd_buf = VK_NULL_HANDLE;
    VkSemaphore sem_acquired = VK_NULL_HANDLE;
    VkSemaphore sem_done = VK_NULL_HANDLE;
    VkFence fence = VK_NULL_HANDLE;
    VkQueryPool query_pool = VK_NULL_HANDLE;
    bool query_pending = false;

    // Staging buffer + optimal upload image (dimensions match post-rotation upload)
    VkBuffer staging_buf = VK_NULL_HANDLE;
    VkDeviceMemory staging_mem = VK_NULL_HANDLE;
    VkDeviceSize staging_size = 0;
    void* staging_map = nullptr;

    VkImage src_image = VK_NULL_HANDLE;
    VkDeviceMemory src_mem = VK_NULL_HANDLE;
    int32_t src_w = 0;
    int32_t src_h = 0;

    int32_t req_w = 0;
    int32_t req_h = 0;
    bool need_recreate = false;
    std::chrono::steady_clock::time_point last_recreate_time{};

    uint64_t frames_presented = 0;
    uint64_t swapchain_recreations = 0;
    uint64_t swapchain_generation = 0;
    uint64_t suboptimal_presents = 0;
    uint64_t out_of_date_count = 0;
    int64_t last_gpu_pass_us = -1;
    int64_t last_cpu_upload_us = 0;
    std::string device_name = "uninitialized";
    std::string last_error;

    uint32_t findMem(uint32_t bits, VkMemoryPropertyFlags flags) const {
        for (uint32_t i = 0; i < mem_props.memoryTypeCount; ++i) {
            if ((bits & (1u << i)) && (mem_props.memoryTypes[i].propertyFlags & flags) == flags) {
                return i;
            }
        }
        return UINT32_MAX;
    }

    bool ensureDevice() {
        if (device != VK_NULL_HANDLE) return true;

        VkApplicationInfo app{};
        app.sType = VK_STRUCTURE_TYPE_APPLICATION_INFO;
        app.pApplicationName = "EIDOLITH Horizon Lab";
        app.applicationVersion = VK_MAKE_VERSION(0, 2, 1);
        app.apiVersion = VK_API_VERSION_1_1;

        const char* inst_exts[] = {
            VK_KHR_SURFACE_EXTENSION_NAME,
            VK_KHR_ANDROID_SURFACE_EXTENSION_NAME,
        };
        VkInstanceCreateInfo ici{};
        ici.sType = VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO;
        ici.pApplicationInfo = &app;
        ici.enabledExtensionCount = 2;
        ici.ppEnabledExtensionNames = inst_exts;

        VkResult r = vkCreateInstance(&ici, nullptr, &instance);
        if (r != VK_SUCCESS) {
            last_error = "vkCreateInstance failed: " + std::to_string(r);
            LOGE("%s", last_error.c_str());
            return false;
        }

        uint32_t count = 0;
        vkEnumeratePhysicalDevices(instance, &count, nullptr);
        if (count == 0) {
            last_error = "no Vulkan physical devices";
            return false;
        }
        std::vector<VkPhysicalDevice> devs(count);
        vkEnumeratePhysicalDevices(instance, &count, devs.data());
        phys = devs[0];
        vkGetPhysicalDeviceProperties(phys, &dev_props);
        vkGetPhysicalDeviceMemoryProperties(phys, &mem_props);
        device_name = dev_props.deviceName;
        timestamp_period_ns = dev_props.limits.timestampPeriod;

        uint32_t qf_count = 0;
        vkGetPhysicalDeviceQueueFamilyProperties(phys, &qf_count, nullptr);
        std::vector<VkQueueFamilyProperties> qfs(qf_count);
        vkGetPhysicalDeviceQueueFamilyProperties(phys, &qf_count, qfs.data());
        bool found = false;
        for (uint32_t i = 0; i < qf_count; ++i) {
            if (qfs[i].queueFlags & VK_QUEUE_GRAPHICS_BIT) {
                queue_family = i;
                timestamp_supported = (qfs[i].timestampValidBits > 0) && (timestamp_period_ns > 0.0f);
                found = true;
                break;
            }
        }
        if (!found) {
            last_error = "no graphics queue family";
            return false;
        }

        float prio = 1.0f;
        VkDeviceQueueCreateInfo qci{};
        qci.sType = VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO;
        qci.queueFamilyIndex = queue_family;
        qci.queueCount = 1;
        qci.pQueuePriorities = &prio;

        const char* dev_exts[] = { VK_KHR_SWAPCHAIN_EXTENSION_NAME };
        VkDeviceCreateInfo dci{};
        dci.sType = VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO;
        dci.queueCreateInfoCount = 1;
        dci.pQueueCreateInfos = &qci;
        dci.enabledExtensionCount = 1;
        dci.ppEnabledExtensionNames = dev_exts;
        r = vkCreateDevice(phys, &dci, nullptr, &device);
        if (r != VK_SUCCESS) {
            last_error = "vkCreateDevice failed: " + std::to_string(r);
            return false;
        }
        vkGetDeviceQueue(device, queue_family, 0, &queue);

        VkCommandPoolCreateInfo cpci{};
        cpci.sType = VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO;
        cpci.flags = VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT;
        cpci.queueFamilyIndex = queue_family;
        if (vkCreateCommandPool(device, &cpci, nullptr, &cmd_pool) != VK_SUCCESS) {
            last_error = "vkCreateCommandPool failed";
            return false;
        }

        VkCommandBufferAllocateInfo cbai{};
        cbai.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO;
        cbai.commandPool = cmd_pool;
        cbai.level = VK_COMMAND_BUFFER_LEVEL_PRIMARY;
        cbai.commandBufferCount = 1;
        if (vkAllocateCommandBuffers(device, &cbai, &cmd_buf) != VK_SUCCESS) {
            last_error = "vkAllocateCommandBuffers failed";
            return false;
        }

        VkSemaphoreCreateInfo sci{};
        sci.sType = VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO;
        vkCreateSemaphore(device, &sci, nullptr, &sem_acquired);
        vkCreateSemaphore(device, &sci, nullptr, &sem_done);

        VkFenceCreateInfo fci{};
        fci.sType = VK_STRUCTURE_TYPE_FENCE_CREATE_INFO;
        fci.flags = VK_FENCE_CREATE_SIGNALED_BIT;
        vkCreateFence(device, &fci, nullptr, &fence);

        if (timestamp_supported) {
            VkQueryPoolCreateInfo qpci{};
            qpci.sType = VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO;
            qpci.queryType = VK_QUERY_TYPE_TIMESTAMP;
            qpci.queryCount = 2;
            if (vkCreateQueryPool(device, &qpci, nullptr, &query_pool) != VK_SUCCESS) {
                timestamp_supported = false;
                query_pool = VK_NULL_HANDLE;
            }
        }
        LOGI("Vulkan initialized on %s (timestamps=%d)", device_name.c_str(), timestamp_supported ? 1 : 0);
        return true;
    }

    void destroySource() {
        if (device == VK_NULL_HANDLE) return;
        if (src_image) { vkDestroyImage(device, src_image, nullptr); src_image = VK_NULL_HANDLE; }
        if (src_mem) { vkFreeMemory(device, src_mem, nullptr); src_mem = VK_NULL_HANDLE; }
        if (staging_map) { vkUnmapMemory(device, staging_mem); staging_map = nullptr; }
        if (staging_buf) { vkDestroyBuffer(device, staging_buf, nullptr); staging_buf = VK_NULL_HANDLE; }
        if (staging_mem) { vkFreeMemory(device, staging_mem, nullptr); staging_mem = VK_NULL_HANDLE; }
        staging_size = 0;
        src_w = src_h = 0;
    }

    bool ensureSource(int32_t w, int32_t h) {
        if (src_w == w && src_h == h && src_image != VK_NULL_HANDLE) return true;
        vkQueueWaitIdle(queue);
        destroySource();
        const VkDeviceSize bytes = VkDeviceSize(w) * VkDeviceSize(h) * 4;

        VkBufferCreateInfo bci{};
        bci.sType = VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO;
        bci.size = bytes;
        bci.usage = VK_BUFFER_USAGE_TRANSFER_SRC_BIT;
        bci.sharingMode = VK_SHARING_MODE_EXCLUSIVE;
        if (vkCreateBuffer(device, &bci, nullptr, &staging_buf) != VK_SUCCESS) return false;
        VkMemoryRequirements mr{};
        vkGetBufferMemoryRequirements(device, staging_buf, &mr);
        uint32_t mti = findMem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT);
        if (mti == UINT32_MAX) return false;
        VkMemoryAllocateInfo mai{};
        mai.sType = VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO;
        mai.allocationSize = mr.size;
        mai.memoryTypeIndex = mti;
        if (vkAllocateMemory(device, &mai, nullptr, &staging_mem) != VK_SUCCESS) return false;
        vkBindBufferMemory(device, staging_buf, staging_mem, 0);
        vkMapMemory(device, staging_mem, 0, bytes, 0, &staging_map);
        staging_size = bytes;

        VkImageCreateInfo ici{};
        ici.sType = VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO;
        ici.imageType = VK_IMAGE_TYPE_2D;
        ici.format = VK_FORMAT_R8G8B8A8_UNORM;
        ici.extent = { uint32_t(w), uint32_t(h), 1 };
        ici.mipLevels = 1;
        ici.arrayLayers = 1;
        ici.samples = VK_SAMPLE_COUNT_1_BIT;
        ici.tiling = VK_IMAGE_TILING_OPTIMAL;
        ici.usage = VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_TRANSFER_SRC_BIT;
        ici.initialLayout = VK_IMAGE_LAYOUT_UNDEFINED;
        if (vkCreateImage(device, &ici, nullptr, &src_image) != VK_SUCCESS) return false;
        vkGetImageMemoryRequirements(device, src_image, &mr);
        mti = findMem(mr.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT);
        if (mti == UINT32_MAX) mti = findMem(mr.memoryTypeBits, 0);
        mai.allocationSize = mr.size;
        mai.memoryTypeIndex = mti;
        if (vkAllocateMemory(device, &mai, nullptr, &src_mem) != VK_SUCCESS) return false;
        vkBindImageMemory(device, src_image, src_mem, 0);

        src_w = w;
        src_h = h;
        return true;
    }

    void destroySwapchain() {
        if (device && swapchain) {
            vkDeviceWaitIdle(device);
            vkDestroySwapchainKHR(device, swapchain, nullptr);
            swapchain = VK_NULL_HANDLE;
            swap_images.clear();
        }
    }

    bool surfaceChangedFromSwapchain(VkSurfaceCapabilitiesKHR& out_caps) {
        if (vkGetPhysicalDeviceSurfaceCapabilitiesKHR(phys, surface, &out_caps) != VK_SUCCESS) {
            return false;
        }
        last_current_transform = out_caps.currentTransform;
        bool extent_changed = (out_caps.currentExtent.width != UINT32_MAX &&
                               (out_caps.currentExtent.width != swap_extent.width ||
                                out_caps.currentExtent.height != swap_extent.height));
        bool transform_changed = (out_caps.currentTransform != swap_pre_transform) &&
                                 isCardinalTransform(out_caps.currentTransform);
        return extent_changed || transform_changed;
    }

    bool createSwapchain() {
        if (surface == VK_NULL_HANDLE || req_w <= 0 || req_h <= 0) return false;
        VkSurfaceCapabilitiesKHR caps{};
        if (vkGetPhysicalDeviceSurfaceCapabilitiesKHR(phys, surface, &caps) != VK_SUCCESS) {
            last_error = "surface capabilities failed";
            return false;
        }
        last_current_transform = caps.currentTransform;

        // Match SurfaceFlinger's currentTransform natively for cardinal rotations so
        // Android DPU does not return VK_SUBOPTIMAL_KHR on every single frame.
        VkSurfaceTransformFlagBitsKHR pre_tx = isCardinalTransform(caps.currentTransform)
            ? caps.currentTransform
            : ((caps.supportedTransforms & VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR)
                   ? VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR
                   : caps.currentTransform);

        VkExtent2D ext = caps.currentExtent;
        if (ext.width == UINT32_MAX) {
            uint32_t w = uint32_t(req_w);
            uint32_t h = uint32_t(req_h);
            if (swapsAxes(pre_tx)) std::swap(w, h);
            ext.width = std::clamp(w, caps.minImageExtent.width, caps.maxImageExtent.width);
            ext.height = std::clamp(h, caps.minImageExtent.height, caps.maxImageExtent.height);
        }
        if (ext.width == 0 || ext.height == 0) return false;

        uint32_t fmt_count = 0;
        vkGetPhysicalDeviceSurfaceFormatsKHR(phys, surface, &fmt_count, nullptr);
        std::vector<VkSurfaceFormatKHR> fmts(fmt_count);
        vkGetPhysicalDeviceSurfaceFormatsKHR(phys, surface, &fmt_count, fmts.data());
        VkSurfaceFormatKHR chosen = fmts[0];
        for (const auto& f : fmts) {
            if (f.format == VK_FORMAT_R8G8B8A8_UNORM) { chosen = f; break; }
        }
        swap_format = chosen.format;

        uint32_t img_count = caps.minImageCount + 1;
        if (caps.maxImageCount > 0 && img_count > caps.maxImageCount) img_count = caps.maxImageCount;

        VkSwapchainKHR old = swapchain;
        VkSwapchainCreateInfoKHR sci{};
        sci.sType = VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR;
        sci.surface = surface;
        sci.minImageCount = img_count;
        sci.imageFormat = chosen.format;
        sci.imageColorSpace = chosen.colorSpace;
        sci.imageExtent = ext;
        sci.imageArrayLayers = 1;
        sci.imageUsage = VK_IMAGE_USAGE_TRANSFER_DST_BIT | VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT;
        sci.imageSharingMode = VK_SHARING_MODE_EXCLUSIVE;
        sci.preTransform = pre_tx;
        sci.compositeAlpha = (caps.supportedCompositeAlpha & VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR)
            ? VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR
            : VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR;
        sci.presentMode = VK_PRESENT_MODE_FIFO_KHR;
        sci.clipped = VK_TRUE;
        sci.oldSwapchain = old;

        VkSwapchainKHR next = VK_NULL_HANDLE;
        VkResult r = vkCreateSwapchainKHR(device, &sci, nullptr, &next);
        if (old) {
            vkDeviceWaitIdle(device);
            vkDestroySwapchainKHR(device, old, nullptr);
        }
        if (r != VK_SUCCESS) {
            last_error = "vkCreateSwapchainKHR failed: " + std::to_string(r);
            swapchain = VK_NULL_HANDLE;
            return false;
        }
        swapchain = next;
        swap_extent = ext;
        swap_pre_transform = pre_tx;
        uint32_t sc_count = 0;
        vkGetSwapchainImagesKHR(device, swapchain, &sc_count, nullptr);
        swap_images.resize(sc_count);
        vkGetSwapchainImagesKHR(device, swapchain, &sc_count, swap_images.data());
        swapchain_generation++;
        if (swapchain_generation > 1) swapchain_recreations++;
        need_recreate = false;
        last_recreate_time = std::chrono::steady_clock::now();
        last_error.clear();
        LOGI("Swapchain gen=%llu %ux%u preTx=0x%x curTx=0x%x",
             (unsigned long long)swapchain_generation, ext.width, ext.height,
             unsigned(pre_tx), unsigned(caps.currentTransform));
        return true;
    }

    void copyWithTransform(const uint32_t* src, int32_t in_w, int32_t in_h,
                           uint32_t* dst, VkSurfaceTransformFlagBitsKHR tx) const {
        if (tx == VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR) {
            // Output dims are (in_h, in_w); pre-rotate 270 deg so compositor's +90 yields upright.
            const int32_t out_w = in_h;
            for (int32_t y = 0; y < in_h; ++y) {
                for (int32_t x = 0; x < in_w; ++x) {
                    int32_t dx = y;
                    int32_t dy = in_w - 1 - x;
                    dst[size_t(dy) * size_t(out_w) + size_t(dx)] = src[size_t(y) * size_t(in_w) + size_t(x)];
                }
            }
        } else if (tx == VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR) {
            // Output dims are (in_h, in_w); pre-rotate 90 deg so compositor's +270 yields upright.
            const int32_t out_w = in_h;
            for (int32_t y = 0; y < in_h; ++y) {
                for (int32_t x = 0; x < in_w; ++x) {
                    int32_t dx = in_h - 1 - y;
                    int32_t dy = x;
                    dst[size_t(dy) * size_t(out_w) + size_t(dx)] = src[size_t(y) * size_t(in_w) + size_t(x)];
                }
            }
        } else if (tx == VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR) {
            for (int32_t y = 0; y < in_h; ++y) {
                for (int32_t x = 0; x < in_w; ++x) {
                    int32_t dx = in_w - 1 - x;
                    int32_t dy = in_h - 1 - y;
                    dst[size_t(dy) * size_t(in_w) + size_t(dx)] = src[size_t(y) * size_t(in_w) + size_t(x)];
                }
            }
        } else {
            std::memcpy(dst, src, size_t(in_w) * size_t(in_h) * 4);
        }
    }

    void barrier(VkImage img, VkImageLayout old_l, VkImageLayout new_l,
                 VkAccessFlags src_a, VkAccessFlags dst_a,
                 VkPipelineStageFlags src_s, VkPipelineStageFlags dst_s) {
        VkImageMemoryBarrier b{};
        b.sType = VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER;
        b.oldLayout = old_l;
        b.newLayout = new_l;
        b.srcAccessMask = src_a;
        b.dstAccessMask = dst_a;
        b.srcQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
        b.dstQueueFamilyIndex = VK_QUEUE_FAMILY_IGNORED;
        b.image = img;
        b.subresourceRange = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 1, 0, 1 };
        vkCmdPipelineBarrier(cmd_buf, src_s, dst_s, 0, 0, nullptr, 0, nullptr, 1, &b);
    }

    void shutdownSurface() {
        destroySwapchain();
        if (device && surface) {
            vkDestroySurfaceKHR(instance, surface, nullptr);
            surface = VK_NULL_HANDLE;
        }
        if (window) {
            ANativeWindow_release(window);
            window = nullptr;
        }
    }

    void shutdownAll() {
        if (device) vkDeviceWaitIdle(device);
        destroySource();
        shutdownSurface();
        if (device) {
            if (query_pool) vkDestroyQueryPool(device, query_pool, nullptr);
            if (fence) vkDestroyFence(device, fence, nullptr);
            if (sem_done) vkDestroySemaphore(device, sem_done, nullptr);
            if (sem_acquired) vkDestroySemaphore(device, sem_acquired, nullptr);
            if (cmd_pool) vkDestroyCommandPool(device, cmd_pool, nullptr);
            vkDestroyDevice(device, nullptr);
            device = VK_NULL_HANDLE;
        }
        if (instance) {
            vkDestroyInstance(instance, nullptr);
            instance = VK_NULL_HANDLE;
        }
    }
};

HorizonVkSurface::HorizonVkSurface() : impl_(new Impl()) {}
HorizonVkSurface::~HorizonVkSurface() {
    impl_->shutdownAll();
    delete impl_;
}

bool HorizonVkSurface::attach(ANativeWindow* window, int32_t width, int32_t height) {
    impl_->shutdownSurface();
    if (!window) return false;
    if (!impl_->ensureDevice()) return false;
    ANativeWindow_acquire(window);
    impl_->window = window;
    impl_->req_w = width;
    impl_->req_h = height;

    VkAndroidSurfaceCreateInfoKHR asci{};
    asci.sType = VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR;
    asci.window = window;
    VkResult r = vkCreateAndroidSurfaceKHR(impl_->instance, &asci, nullptr, &impl_->surface);
    if (r != VK_SUCCESS) {
        impl_->last_error = "vkCreateAndroidSurfaceKHR failed: " + std::to_string(r);
        impl_->shutdownSurface();
        return false;
    }
    return impl_->createSwapchain();
}

void HorizonVkSurface::resize(int32_t width, int32_t height) {
    if (width != impl_->req_w || height != impl_->req_h) {
        impl_->req_w = width;
        impl_->req_h = height;
        impl_->need_recreate = true;
    }
}

void HorizonVkSurface::detach() {
    impl_->shutdownSurface();
}

bool HorizonVkSurface::presentRgba(const uint32_t* pixels, int32_t in_w, int32_t in_h) {
    if (!pixels || in_w <= 0 || in_h <= 0 || impl_->surface == VK_NULL_HANDLE) return false;
    if (impl_->need_recreate || impl_->swapchain == VK_NULL_HANDLE) {
        if (!impl_->createSwapchain()) return false;
    }

    const int32_t up_w = swapsAxes(impl_->swap_pre_transform) ? in_h : in_w;
    const int32_t up_h = swapsAxes(impl_->swap_pre_transform) ? in_w : in_h;
    if (!impl_->ensureSource(up_w, up_h)) return false;

    const auto t0 = std::chrono::steady_clock::now();
    vkWaitForFences(impl_->device, 1, &impl_->fence, VK_TRUE, UINT64_MAX);

    if (impl_->query_pending && impl_->query_pool != VK_NULL_HANDLE) {
        uint64_t ts[2] = {0, 0};
        if (vkGetQueryPoolResults(impl_->device, impl_->query_pool, 0, 2, sizeof(ts), ts,
                                  sizeof(uint64_t), VK_QUERY_RESULT_64_BIT) == VK_SUCCESS) {
            if (ts[1] >= ts[0]) {
                double ns = double(ts[1] - ts[0]) * double(impl_->timestamp_period_ns);
                impl_->last_gpu_pass_us = int64_t(ns / 1000.0);
            }
        }
        impl_->query_pending = false;
    }

    uint32_t img_idx = 0;
    VkResult ar = vkAcquireNextImageKHR(impl_->device, impl_->swapchain, 50'000'000ULL,
                                        impl_->sem_acquired, VK_NULL_HANDLE, &img_idx);
    if (ar == VK_ERROR_OUT_OF_DATE_KHR) {
        impl_->out_of_date_count++;
        impl_->need_recreate = true;
        return false;
    }
    if (ar != VK_SUCCESS && ar != VK_SUBOPTIMAL_KHR) {
        impl_->last_error = "vkAcquireNextImageKHR failed: " + std::to_string(ar);
        return false;
    }
    if (ar == VK_SUBOPTIMAL_KHR) {
        impl_->suboptimal_presents++;
    }

    impl_->copyWithTransform(pixels, in_w, in_h,
                             static_cast<uint32_t*>(impl_->staging_map),
                             impl_->swap_pre_transform);
    impl_->last_cpu_upload_us = std::chrono::duration_cast<std::chrono::microseconds>(
        std::chrono::steady_clock::now() - t0).count();

    vkResetFences(impl_->device, 1, &impl_->fence);
    vkResetCommandBuffer(impl_->cmd_buf, 0);

    VkCommandBufferBeginInfo bi{};
    bi.sType = VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO;
    bi.flags = VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT;
    vkBeginCommandBuffer(impl_->cmd_buf, &bi);

    if (impl_->query_pool != VK_NULL_HANDLE) {
        vkCmdResetQueryPool(impl_->cmd_buf, impl_->query_pool, 0, 2);
        vkCmdWriteTimestamp(impl_->cmd_buf, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, impl_->query_pool, 0);
    }

    impl_->barrier(impl_->src_image, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                   0, VK_ACCESS_TRANSFER_WRITE_BIT, VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);

    VkBufferImageCopy region{};
    region.imageSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 };
    region.imageExtent = { uint32_t(up_w), uint32_t(up_h), 1 };
    vkCmdCopyBufferToImage(impl_->cmd_buf, impl_->staging_buf, impl_->src_image,
                           VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &region);

    impl_->barrier(impl_->src_image, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                   VK_ACCESS_TRANSFER_WRITE_BIT, VK_ACCESS_TRANSFER_READ_BIT,
                   VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);

    VkImage dst = impl_->swap_images[img_idx];
    impl_->barrier(dst, VK_IMAGE_LAYOUT_UNDEFINED, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                   0, VK_ACCESS_TRANSFER_WRITE_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_TRANSFER_BIT);

    VkImageBlit blit{};
    blit.srcSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 };
    blit.srcOffsets[1] = { up_w, up_h, 1 };
    blit.dstSubresource = { VK_IMAGE_ASPECT_COLOR_BIT, 0, 0, 1 };
    blit.dstOffsets[1] = { int32_t(impl_->swap_extent.width), int32_t(impl_->swap_extent.height), 1 };
    vkCmdBlitImage(impl_->cmd_buf, impl_->src_image, VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                   dst, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, 1, &blit, VK_FILTER_NEAREST);

    impl_->barrier(dst, VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL, VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
                   VK_ACCESS_TRANSFER_WRITE_BIT, 0,
                   VK_PIPELINE_STAGE_TRANSFER_BIT, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT);

    if (impl_->query_pool != VK_NULL_HANDLE) {
        vkCmdWriteTimestamp(impl_->cmd_buf, VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT, impl_->query_pool, 1);
        impl_->query_pending = true;
    }

    vkEndCommandBuffer(impl_->cmd_buf);

    VkPipelineStageFlags wait_stage = VK_PIPELINE_STAGE_TRANSFER_BIT;
    VkSubmitInfo si{};
    si.sType = VK_STRUCTURE_TYPE_SUBMIT_INFO;
    si.waitSemaphoreCount = 1;
    si.pWaitSemaphores = &impl_->sem_acquired;
    si.pWaitDstStageMask = &wait_stage;
    si.commandBufferCount = 1;
    si.pCommandBuffers = &impl_->cmd_buf;
    si.signalSemaphoreCount = 1;
    si.pSignalSemaphores = &impl_->sem_done;
    if (vkQueueSubmit(impl_->queue, 1, &si, impl_->fence) != VK_SUCCESS) {
        impl_->last_error = "vkQueueSubmit failed";
        return false;
    }

    VkPresentInfoKHR pi{};
    pi.sType = VK_STRUCTURE_TYPE_PRESENT_INFO_KHR;
    pi.waitSemaphoreCount = 1;
    pi.pWaitSemaphores = &impl_->sem_done;
    pi.swapchainCount = 1;
    pi.pSwapchains = &impl_->swapchain;
    pi.pImageIndices = &img_idx;
    VkResult pr = vkQueuePresentKHR(impl_->queue, &pi);

    if (pr == VK_ERROR_OUT_OF_DATE_KHR) {
        impl_->out_of_date_count++;
        impl_->need_recreate = true;
        return false;
    }
    if (pr == VK_SUBOPTIMAL_KHR) {
        impl_->suboptimal_presents++;
        // ONLY recreate if extent or transform actually changed AND cooldown elapsed!
        auto elapsed = std::chrono::duration_cast<std::chrono::milliseconds>(
            std::chrono::steady_clock::now() - impl_->last_recreate_time).count();
        if (elapsed >= 250) {
            VkSurfaceCapabilitiesKHR caps{};
            if (impl_->surfaceChangedFromSwapchain(caps)) {
                impl_->need_recreate = true;
            }
        }
        impl_->frames_presented++;
        return true;
    }
    if (pr == VK_SUCCESS) {
        impl_->frames_presented++;
        return true;
    }
    impl_->last_error = "vkQueuePresentKHR failed: " + std::to_string(pr);
    return false;
}

HorizonVkStats HorizonVkSurface::stats() const {
    return HorizonVkStats{
        impl_->frames_presented,
        impl_->swapchain_recreations,
        impl_->swapchain_generation,
        impl_->suboptimal_presents,
        impl_->out_of_date_count,
        impl_->last_gpu_pass_us,
        impl_->last_cpu_upload_us,
        impl_->swap_extent.width,
        impl_->swap_extent.height,
        (impl_->swapchain != VK_NULL_HANDLE) ? 1u : 0u,
        impl_->timestamp_supported ? 1u : 0u,
        uint32_t(impl_->swap_pre_transform),
        uint32_t(impl_->last_current_transform),
    };
}

std::string HorizonVkSurface::deviceName() const { return impl_->device_name; }
std::string HorizonVkSurface::lastError() const { return impl_->last_error; }
