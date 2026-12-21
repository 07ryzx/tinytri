#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::ptr;

use super::ffi::{HINSTANCE, HWND};
use super::vulkan3d::{
    self, FnCmdBeginRenderPass, FnCmdBindPipeline, FnCmdBindVertexBuffers, FnCmdDraw,
    FnCmdEndRenderPass, FnCmdSetScissor, FnCmdSetViewport, FnCreateFramebuffer,
    FnCreateGraphicsPipelines, FnCreateImageView, FnCreatePipelineLayout, FnCreateRenderPass,
    FnCreateShaderModule, FnDestroyFramebuffer, FnDestroyImageView, FnDestroyPipeline,
    FnDestroyPipelineLayout, FnDestroyRenderPass, FnDestroyShaderModule, GpuVertex,
    VkClearDepthStencilValue, VkClearValue, VkComponentMapping, VkFramebufferCreateInfo,
    VkImageSubresourceRange as V3dRange, VkImageViewCreateInfo, VkRect2D, VkRenderPassBeginInfo,
    VkViewport,
};
use crate::fb::Framebuffer;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lpLibFileName: *const u8) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    fn FreeLibrary(hLibModule: *mut c_void) -> i32;
}

type VkBool32 = u32;
type VkFlags = u32;
type VkDeviceSize = u64;
type VkResult = i32;
type VkInstance = u64;
type VkPhysicalDevice = u64;
type VkDevice = u64;
type VkQueue = u64;
type VkSurfaceKHR = u64;
type VkSwapchainKHR = u64;
type VkImage = u64;
type VkBuffer = u64;
type VkDeviceMemory = u64;
type VkCommandPool = u64;
type VkCommandBuffer = u64;
type VkSemaphore = u64;
type VkFence = u64;

const VK_SUCCESS: VkResult = 0;
const VK_SUBOPTIMAL_KHR: VkResult = 1000001003;
const VK_ERROR_OUT_OF_DATE_KHR: VkResult = -1000001004;

const VK_STRUCTURE_TYPE_APPLICATION_INFO: i32 = 0;
const VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO: i32 = 1;
const VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO: i32 = 2;
const VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO: i32 = 3;
const VK_STRUCTURE_TYPE_SUBMIT_INFO: i32 = 4;
const VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO: i32 = 5;
const VK_STRUCTURE_TYPE_FENCE_CREATE_INFO: i32 = 8;
const VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO: i32 = 9;
const VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO: i32 = 12;
const VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO: i32 = 14;
const VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO: i32 = 39;
const VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO: i32 = 40;
const VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO: i32 = 42;
const VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER: i32 = 45;
const VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR: i32 = 1000009000;
const VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR: i32 = 1000001000;
const VK_STRUCTURE_TYPE_PRESENT_INFO_KHR: i32 = 1000001001;

const VK_QUEUE_GRAPHICS_BIT: VkFlags = 0x1;
const VK_QUEUE_TRANSFER_BIT: VkFlags = 0x4;
const VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT: VkFlags = 0x2;
const VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT: VkFlags = 0x1;
const VK_FENCE_CREATE_SIGNALED_BIT: VkFlags = 0x1;

const VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT: VkFlags = 0x1;
const VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT: VkFlags = 0x2;
const VK_MEMORY_PROPERTY_HOST_COHERENT_BIT: VkFlags = 0x4;

const VK_BUFFER_USAGE_TRANSFER_SRC_BIT: VkFlags = 0x1;

const VK_IMAGE_USAGE_TRANSFER_SRC_BIT: VkFlags = 0x1;
const VK_IMAGE_USAGE_TRANSFER_DST_BIT: VkFlags = 0x2;
const VK_IMAGE_TYPE_2D: i32 = 1;
const VK_IMAGE_TILING_OPTIMAL: i32 = 0;
const VK_SHARING_MODE_EXCLUSIVE: i32 = 0;
const VK_SAMPLE_COUNT_1_BIT: VkFlags = 0x1;

const VK_IMAGE_LAYOUT_UNDEFINED: i32 = 0;
const VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL: i32 = 6;
const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: i32 = 7;
const VK_IMAGE_LAYOUT_PRESENT_SRC_KHR: i32 = 1000001002;

const VK_FORMAT_B8G8R8A8_UNORM: i32 = 44;
const VK_FORMAT_B8G8R8A8_SRGB: i32 = 50;
const VK_COLOR_SPACE_SRGB_NONLINEAR_KHR: i32 = 0;
const VK_PRESENT_MODE_IMMEDIATE_KHR: i32 = 0;
const VK_PRESENT_MODE_MAILBOX_KHR: i32 = 1;
const VK_PRESENT_MODE_FIFO_KHR: i32 = 2;
const VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR: VkFlags = 0x1;
const VK_IMAGE_ASPECT_COLOR_BIT: VkFlags = 0x1;
const VK_FILTER_NEAREST: i32 = 0;
const VK_FILTER_LINEAR: i32 = 1;

const VK_ACCESS_TRANSFER_READ_BIT: VkFlags = 0x800;
const VK_ACCESS_TRANSFER_WRITE_BIT: VkFlags = 0x1000;
const VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT: VkFlags = 0x1;
const VK_PIPELINE_STAGE_TRANSFER_BIT: VkFlags = 0x1000;
const VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT: VkFlags = 0x2000;

const VK_QUEUE_FAMILY_IGNORED: u32 = u32::MAX;

#[repr(C)]
struct VkApplicationInfo {
    sType: i32,
    pNext: *const c_void,
    pApplicationName: *const u8,
    applicationVersion: u32,
    pEngineName: *const u8,
    engineVersion: u32,
    apiVersion: u32,
}

#[repr(C)]
struct VkInstanceCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    pApplicationInfo: *const VkApplicationInfo,
    enabledLayerCount: u32,
    ppEnabledLayerNames: *const *const u8,
    enabledExtensionCount: u32,
    ppEnabledExtensionNames: *const *const u8,
}

#[repr(C)]
struct VkWin32SurfaceCreateInfoKHR {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    hinstance: HINSTANCE,
    hwnd: HWND,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VkExtent3D {
    width: u32,
    height: u32,
    depth: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VkExtent2D {
    width: u32,
    height: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VkOffset3D {
    x: i32,
    y: i32,
    z: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VkQueueFamilyProperties {
    queueFlags: VkFlags,
    queueCount: u32,
    timestampValidBits: u32,
    minImageTransferGranularity: VkExtent3D,
}

#[repr(C)]
struct VkDeviceQueueCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    queueFamilyIndex: u32,
    queueCount: u32,
    pQueuePriorities: *const f32,
}

#[repr(C)]
struct VkDeviceCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    queueCreateInfoCount: u32,
    pQueueCreateInfos: *const VkDeviceQueueCreateInfo,
    enabledLayerCount: u32,
    ppEnabledLayerNames: *const *const u8,
    enabledExtensionCount: u32,
    ppEnabledExtensionNames: *const *const u8,
    pEnabledFeatures: *const c_void,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VkSurfaceCapabilitiesKHR {
    minImageCount: u32,
    maxImageCount: u32,
    currentExtent: VkExtent2D,
    minImageExtent: VkExtent2D,
    maxImageExtent: VkExtent2D,
    maxImageArrayLayers: u32,
    supportedTransforms: VkFlags,
    currentTransform: VkFlags,
    supportedCompositeAlpha: VkFlags,
    supportedUsageFlags: VkFlags,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VkSurfaceFormatKHR {
    format: i32,
    colorSpace: i32,
}

#[repr(C)]
struct VkSwapchainCreateInfoKHR {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    surface: VkSurfaceKHR,
    minImageCount: u32,
    imageFormat: i32,
    imageColorSpace: i32,
    imageExtent: VkExtent2D,
    imageArrayLayers: u32,
    imageUsage: VkFlags,
    imageSharingMode: i32,
    queueFamilyIndexCount: u32,
    pQueueFamilyIndices: *const u32,
    preTransform: VkFlags,
    compositeAlpha: VkFlags,
    presentMode: i32,
    clipped: VkBool32,
    oldSwapchain: VkSwapchainKHR,
}

#[repr(C)]
struct VkMemoryType {
    propertyFlags: VkFlags,
    heapIndex: u32,
}

#[repr(C)]
struct VkMemoryHeap {
    size: VkDeviceSize,
    flags: VkFlags,
}

#[repr(C)]
struct VkPhysicalDeviceMemoryProperties {
    memoryTypeCount: u32,
    memoryTypes: [VkMemoryType; 32],
    memoryHeapCount: u32,
    memoryHeaps: [VkMemoryHeap; 16],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct VkMemoryRequirements {
    size: VkDeviceSize,
    alignment: VkDeviceSize,
    memoryTypeBits: u32,
}

#[repr(C)]
struct VkMemoryAllocateInfo {
    sType: i32,
    pNext: *const c_void,
    allocationSize: VkDeviceSize,
    memoryTypeIndex: u32,
}

#[repr(C)]
struct VkBufferCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    size: VkDeviceSize,
    usage: VkFlags,
    sharingMode: i32,
    queueFamilyIndexCount: u32,
    pQueueFamilyIndices: *const u32,
}

#[repr(C)]
struct VkImageCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    imageType: i32,
    format: i32,
    extent: VkExtent3D,
    mipLevels: u32,
    arrayLayers: u32,
    samples: VkFlags,
    tiling: i32,
    usage: VkFlags,
    sharingMode: i32,
    queueFamilyIndexCount: u32,
    pQueueFamilyIndices: *const u32,
    initialLayout: i32,
}

#[repr(C)]
struct VkCommandPoolCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    queueFamilyIndex: u32,
}

#[repr(C)]
struct VkCommandBufferAllocateInfo {
    sType: i32,
    pNext: *const c_void,
    commandPool: VkCommandPool,
    level: i32,
    commandBufferCount: u32,
}

#[repr(C)]
struct VkCommandBufferBeginInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
    pInheritanceInfo: *const c_void,
}

#[repr(C)]
struct VkSemaphoreCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
}

#[repr(C)]
struct VkFenceCreateInfo {
    sType: i32,
    pNext: *const c_void,
    flags: VkFlags,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VkImageSubresourceRange {
    aspectMask: VkFlags,
    baseMipLevel: u32,
    levelCount: u32,
    baseArrayLayer: u32,
    layerCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct VkImageSubresourceLayers {
    aspectMask: VkFlags,
    mipLevel: u32,
    baseArrayLayer: u32,
    layerCount: u32,
}

#[repr(C)]
struct VkImageMemoryBarrier {
    sType: i32,
    pNext: *const c_void,
    srcAccessMask: VkFlags,
    dstAccessMask: VkFlags,
    oldLayout: i32,
    newLayout: i32,
    srcQueueFamilyIndex: u32,
    dstQueueFamilyIndex: u32,
    image: VkImage,
    subresourceRange: VkImageSubresourceRange,
}

#[repr(C)]
struct VkBufferImageCopy {
    bufferOffset: VkDeviceSize,
    bufferRowLength: u32,
    bufferImageHeight: u32,
    imageSubresource: VkImageSubresourceLayers,
    imageOffset: VkOffset3D,
    imageExtent: VkExtent3D,
}

#[repr(C)]
struct VkImageBlit {
    srcSubresource: VkImageSubresourceLayers,
    srcOffsets: [VkOffset3D; 2],
    dstSubresource: VkImageSubresourceLayers,
    dstOffsets: [VkOffset3D; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
union VkClearColorValue {
    float32: [f32; 4],
    uint32: [u32; 4],
}

#[repr(C)]
struct VkSubmitInfo {
    sType: i32,
    pNext: *const c_void,
    waitSemaphoreCount: u32,
    pWaitSemaphores: *const VkSemaphore,
    pWaitDstStageMask: *const VkFlags,
    commandBufferCount: u32,
    pCommandBuffers: *const VkCommandBuffer,
    signalSemaphoreCount: u32,
    pSignalSemaphores: *const VkSemaphore,
}

#[repr(C)]
struct VkPresentInfoKHR {
    sType: i32,
    pNext: *const c_void,
    waitSemaphoreCount: u32,
    pWaitSemaphores: *const VkSemaphore,
    swapchainCount: u32,
    pSwapchains: *const VkSwapchainKHR,
    pImageIndices: *const u32,
    pResults: *mut VkResult,
}

type FnGetInstanceProcAddr = unsafe extern "system" fn(VkInstance, *const u8) -> *const c_void;
type FnCreateInstance = unsafe extern "system" fn(*const VkInstanceCreateInfo, *const c_void, *mut VkInstance) -> VkResult;
type FnDestroyInstance = unsafe extern "system" fn(VkInstance, *const c_void);
type FnEnumeratePhysicalDevices = unsafe extern "system" fn(VkInstance, *mut u32, *mut VkPhysicalDevice) -> VkResult;
type FnGetPhysicalDeviceQueueFamilyProperties = unsafe extern "system" fn(VkPhysicalDevice, *mut u32, *mut VkQueueFamilyProperties);
type FnGetPhysicalDeviceMemoryProperties = unsafe extern "system" fn(VkPhysicalDevice, *mut VkPhysicalDeviceMemoryProperties);
type FnGetPhysicalDeviceSurfaceSupportKHR = unsafe extern "system" fn(VkPhysicalDevice, u32, VkSurfaceKHR, *mut VkBool32) -> VkResult;
type FnGetPhysicalDeviceSurfaceCapabilitiesKHR = unsafe extern "system" fn(VkPhysicalDevice, VkSurfaceKHR, *mut VkSurfaceCapabilitiesKHR) -> VkResult;
type FnGetPhysicalDeviceSurfaceFormatsKHR = unsafe extern "system" fn(VkPhysicalDevice, VkSurfaceKHR, *mut u32, *mut VkSurfaceFormatKHR) -> VkResult;
type FnGetPhysicalDeviceSurfacePresentModesKHR = unsafe extern "system" fn(VkPhysicalDevice, VkSurfaceKHR, *mut u32, *mut i32) -> VkResult;
type FnCreateWin32SurfaceKHR = unsafe extern "system" fn(VkInstance, *const VkWin32SurfaceCreateInfoKHR, *const c_void, *mut VkSurfaceKHR) -> VkResult;
type FnDestroySurfaceKHR = unsafe extern "system" fn(VkInstance, VkSurfaceKHR, *const c_void);
type FnCreateDevice = unsafe extern "system" fn(VkPhysicalDevice, *const VkDeviceCreateInfo, *const c_void, *mut VkDevice) -> VkResult;
type FnDestroyDevice = unsafe extern "system" fn(VkDevice, *const c_void);
type FnGetDeviceQueue = unsafe extern "system" fn(VkDevice, u32, u32, *mut VkQueue);
type FnDeviceWaitIdle = unsafe extern "system" fn(VkDevice) -> VkResult;
type FnCreateSwapchainKHR = unsafe extern "system" fn(VkDevice, *const VkSwapchainCreateInfoKHR, *const c_void, *mut VkSwapchainKHR) -> VkResult;
type FnDestroySwapchainKHR = unsafe extern "system" fn(VkDevice, VkSwapchainKHR, *const c_void);
type FnGetSwapchainImagesKHR = unsafe extern "system" fn(VkDevice, VkSwapchainKHR, *mut u32, *mut VkImage) -> VkResult;
type FnAcquireNextImageKHR = unsafe extern "system" fn(VkDevice, VkSwapchainKHR, u64, VkSemaphore, VkFence, *mut u32) -> VkResult;
type FnQueuePresentKHR = unsafe extern "system" fn(VkQueue, *const VkPresentInfoKHR) -> VkResult;
type FnCreateBuffer = unsafe extern "system" fn(VkDevice, *const VkBufferCreateInfo, *const c_void, *mut VkBuffer) -> VkResult;
type FnDestroyBuffer = unsafe extern "system" fn(VkDevice, VkBuffer, *const c_void);
type FnGetBufferMemoryRequirements = unsafe extern "system" fn(VkDevice, VkBuffer, *mut VkMemoryRequirements);
type FnBindBufferMemory = unsafe extern "system" fn(VkDevice, VkBuffer, VkDeviceMemory, VkDeviceSize) -> VkResult;
type FnCreateImage = unsafe extern "system" fn(VkDevice, *const VkImageCreateInfo, *const c_void, *mut VkImage) -> VkResult;
type FnDestroyImage = unsafe extern "system" fn(VkDevice, VkImage, *const c_void);
type FnGetImageMemoryRequirements = unsafe extern "system" fn(VkDevice, VkImage, *mut VkMemoryRequirements);
type FnBindImageMemory = unsafe extern "system" fn(VkDevice, VkImage, VkDeviceMemory, VkDeviceSize) -> VkResult;
type FnAllocateMemory = unsafe extern "system" fn(VkDevice, *const VkMemoryAllocateInfo, *const c_void, *mut VkDeviceMemory) -> VkResult;
type FnFreeMemory = unsafe extern "system" fn(VkDevice, VkDeviceMemory, *const c_void);
type FnMapMemory = unsafe extern "system" fn(VkDevice, VkDeviceMemory, VkDeviceSize, VkDeviceSize, VkFlags, *mut *mut c_void) -> VkResult;
type FnUnmapMemory = unsafe extern "system" fn(VkDevice, VkDeviceMemory);
type FnCreateCommandPool = unsafe extern "system" fn(VkDevice, *const VkCommandPoolCreateInfo, *const c_void, *mut VkCommandPool) -> VkResult;
type FnDestroyCommandPool = unsafe extern "system" fn(VkDevice, VkCommandPool, *const c_void);
type FnAllocateCommandBuffers = unsafe extern "system" fn(VkDevice, *const VkCommandBufferAllocateInfo, *mut VkCommandBuffer) -> VkResult;
type FnBeginCommandBuffer = unsafe extern "system" fn(VkCommandBuffer, *const VkCommandBufferBeginInfo) -> VkResult;
type FnEndCommandBuffer = unsafe extern "system" fn(VkCommandBuffer) -> VkResult;
type FnResetCommandBuffer = unsafe extern "system" fn(VkCommandBuffer, VkFlags) -> VkResult;
type FnCmdPipelineBarrier = unsafe extern "system" fn(VkCommandBuffer, VkFlags, VkFlags, VkFlags, u32, *const c_void, u32, *const c_void, u32, *const VkImageMemoryBarrier);
type FnCmdCopyBufferToImage = unsafe extern "system" fn(VkCommandBuffer, VkBuffer, VkImage, i32, u32, *const VkBufferImageCopy);
type FnCmdBlitImage = unsafe extern "system" fn(VkCommandBuffer, VkImage, i32, VkImage, i32, u32, *const VkImageBlit, i32);
type FnCmdClearColorImage = unsafe extern "system" fn(VkCommandBuffer, VkImage, i32, *const VkClearColorValue, u32, *const VkImageSubresourceRange);
type FnCreateSemaphore = unsafe extern "system" fn(VkDevice, *const VkSemaphoreCreateInfo, *const c_void, *mut VkSemaphore) -> VkResult;
type FnDestroySemaphore = unsafe extern "system" fn(VkDevice, VkSemaphore, *const c_void);
type FnCreateFence = unsafe extern "system" fn(VkDevice, *const VkFenceCreateInfo, *const c_void, *mut VkFence) -> VkResult;
type FnDestroyFence = unsafe extern "system" fn(VkDevice, VkFence, *const c_void);
type FnWaitForFences = unsafe extern "system" fn(VkDevice, u32, *const VkFence, VkBool32, u64) -> VkResult;
type FnResetFences = unsafe extern "system" fn(VkDevice, u32, *const VkFence) -> VkResult;
type FnQueueSubmit = unsafe extern "system" fn(VkQueue, u32, *const VkSubmitInfo, VkFence) -> VkResult;

unsafe fn load_fn<T>(get: FnGetInstanceProcAddr, inst: VkInstance, name: &[u8]) -> Option<T> {
    let p = get(inst, name.as_ptr());
    if p.is_null() {
        None
    } else {
        Some(std::mem::transmute_copy(&p))
    }
}

const MAX_IN_FLIGHT: usize = 2;

pub struct VulkanPresenter {
    lib: *mut c_void,
    instance: VkInstance,
    phys: VkPhysicalDevice,
    device: VkDevice,
    queue: VkQueue,
    surface: VkSurfaceKHR,
    swapchain: VkSwapchainKHR,
    swap_images: Vec<VkImage>,
    render_done_sems: Vec<VkSemaphore>,
    swap_extent: VkExtent2D,
    swap_format: i32,
    vsync: bool,
    dirty_swapchain: bool,
    frame_slot: usize,
    staging_buf: VkBuffer,
    staging_mem: VkDeviceMemory,
    staging_ptr: *mut u32,
    staging_w: usize,
    staging_h: usize,
    gpu_img: VkImage,
    gpu_mem: VkDeviceMemory,
    cmd_pool: VkCommandPool,
    cmd_bufs: [VkCommandBuffer; MAX_IN_FLIGHT],
    img_avail: [VkSemaphore; MAX_IN_FLIGHT],
    fences: [VkFence; MAX_IN_FLIGHT],

    fn_destroy_instance: FnDestroyInstance,
    fn_get_caps: FnGetPhysicalDeviceSurfaceCapabilitiesKHR,
    fn_get_formats: FnGetPhysicalDeviceSurfaceFormatsKHR,
    fn_get_present_modes: FnGetPhysicalDeviceSurfacePresentModesKHR,
    fn_destroy_surface: FnDestroySurfaceKHR,
    fn_destroy_device: FnDestroyDevice,
    fn_device_wait_idle: FnDeviceWaitIdle,
    fn_create_swapchain: FnCreateSwapchainKHR,
    fn_destroy_swapchain: FnDestroySwapchainKHR,
    fn_get_swap_images: FnGetSwapchainImagesKHR,
    fn_acquire: FnAcquireNextImageKHR,
    fn_present: FnQueuePresentKHR,
    fn_create_buf: FnCreateBuffer,
    fn_destroy_buf: FnDestroyBuffer,
    fn_buf_mem_req: FnGetBufferMemoryRequirements,
    fn_bind_buf_mem: FnBindBufferMemory,
    fn_create_img: FnCreateImage,
    fn_destroy_img: FnDestroyImage,
    fn_img_mem_req: FnGetImageMemoryRequirements,
    fn_bind_img_mem: FnBindImageMemory,
    fn_alloc_mem: FnAllocateMemory,
    fn_free_mem: FnFreeMemory,
    fn_map_mem: FnMapMemory,
    fn_unmap_mem: FnUnmapMemory,
    fn_destroy_pool: FnDestroyCommandPool,
    fn_begin_cmd: FnBeginCommandBuffer,
    fn_end_cmd: FnEndCommandBuffer,
    fn_reset_cmd: FnResetCommandBuffer,
    fn_barrier: FnCmdPipelineBarrier,
    fn_copy_buf_img: FnCmdCopyBufferToImage,
    fn_blit_img: FnCmdBlitImage,
    fn_clear_img: FnCmdClearColorImage,
    fn_create_sem: FnCreateSemaphore,
    fn_destroy_sem: FnDestroySemaphore,
    fn_destroy_fence: FnDestroyFence,
    fn_wait_fences: FnWaitForFences,
    fn_reset_fences: FnResetFences,
    fn_submit: FnQueueSubmit,
    mem_props: VkPhysicalDeviceMemoryProperties,

    // Hardware 3D triangle rasterization pipeline (SPIR-V shaders + depth buffer)
    gpu3d_enabled: bool,
    swap_views: Vec<u64>,
    depth_img: VkImage,
    depth_mem: VkDeviceMemory,
    depth_view: u64,
    render_pass: u64,
    pipe_layout: u64,
    pipeline: u64,
    framebuffers: Vec<u64>,
    vbuf: VkBuffer,
    vbuf_mem: VkDeviceMemory,
    vbuf_ptr: *mut GpuVertex,
    vbuf_cap: usize,
    pending_verts: Vec<GpuVertex>,
    fn_create_sm: Option<FnCreateShaderModule>,
    fn_destroy_sm: Option<FnDestroyShaderModule>,
    fn_create_iv: Option<FnCreateImageView>,
    fn_destroy_iv: Option<FnDestroyImageView>,
    fn_create_rp: Option<FnCreateRenderPass>,
    fn_destroy_rp: Option<FnDestroyRenderPass>,
    fn_create_fb: Option<FnCreateFramebuffer>,
    fn_destroy_fb: Option<FnDestroyFramebuffer>,
    fn_create_pl: Option<FnCreatePipelineLayout>,
    fn_destroy_pl: Option<FnDestroyPipelineLayout>,
    fn_create_gp: Option<FnCreateGraphicsPipelines>,
    fn_destroy_gp: Option<FnDestroyPipeline>,
    fn_begin_rp: Option<FnCmdBeginRenderPass>,
    fn_end_rp: Option<FnCmdEndRenderPass>,
    fn_bind_pipe: Option<FnCmdBindPipeline>,
    fn_bind_vbuf: Option<FnCmdBindVertexBuffers>,
    fn_set_vp: Option<FnCmdSetViewport>,
    fn_set_sc: Option<FnCmdSetScissor>,
    fn_draw: Option<FnCmdDraw>,
}

fn find_mem_type(props: &VkPhysicalDeviceMemoryProperties, bits: u32, wanted: VkFlags) -> Option<u32> {
    for i in 0..props.memoryTypeCount {
        if (bits & (1 << i)) != 0 && (props.memoryTypes[i as usize].propertyFlags & wanted) == wanted {
            return Some(i);
        }
    }
    None
}

impl VulkanPresenter {
    pub fn new(hinst: HINSTANCE, hwnd: HWND, width: usize, height: usize) -> Option<Self> {
        unsafe {
            let lib = LoadLibraryA(b"vulkan-1.dll\0".as_ptr());
            if lib.is_null() {
                return None;
            }
            let get_ptr = GetProcAddress(lib, b"vkGetInstanceProcAddr\0".as_ptr());
            if get_ptr.is_null() {
                FreeLibrary(lib);
                return None;
            }
            let get_iproc: FnGetInstanceProcAddr = std::mem::transmute(get_ptr);
            let Some(fn_create_inst) = load_fn::<FnCreateInstance>(get_iproc, 0, b"vkCreateInstance\0") else {
                FreeLibrary(lib);
                return None;
            };

            let app_info = VkApplicationInfo {
                sType: VK_STRUCTURE_TYPE_APPLICATION_INFO,
                pNext: ptr::null(),
                pApplicationName: b"tinytri\0".as_ptr(),
                applicationVersion: 1,
                pEngineName: b"tinytri\0".as_ptr(),
                engineVersion: 1,
                apiVersion: (1 << 22) | (1 << 12),
            };
            let inst_exts = [
                b"VK_KHR_surface\0".as_ptr(),
                b"VK_KHR_win32_surface\0".as_ptr(),
            ];
            let ici = VkInstanceCreateInfo {
                sType: VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO,
                pNext: ptr::null(),
                flags: 0,
                pApplicationInfo: &app_info,
                enabledLayerCount: 0,
                ppEnabledLayerNames: ptr::null(),
                enabledExtensionCount: inst_exts.len() as u32,
                ppEnabledExtensionNames: inst_exts.as_ptr(),
            };
            let mut instance: VkInstance = 0;
            if fn_create_inst(&ici, ptr::null(), &mut instance) != VK_SUCCESS || instance == 0 {
                FreeLibrary(lib);
                return None;
            }

            macro_rules! inst_fn {
                ($name:literal, $ty:ty) => {
                    match load_fn::<$ty>(get_iproc, instance, $name) {
                        Some(f) => f,
                        None => {
                            if let Some(d) = load_fn::<FnDestroyInstance>(get_iproc, instance, b"vkDestroyInstance\0") {
                                d(instance, ptr::null());
                            }
                            FreeLibrary(lib);
                            return None;
                        }
                    }
                };
            }

            let fn_destroy_instance = inst_fn!(b"vkDestroyInstance\0", FnDestroyInstance);
            let fn_enum_phys = inst_fn!(b"vkEnumeratePhysicalDevices\0", FnEnumeratePhysicalDevices);
            let fn_get_qf = inst_fn!(b"vkGetPhysicalDeviceQueueFamilyProperties\0", FnGetPhysicalDeviceQueueFamilyProperties);
            let fn_get_mem = inst_fn!(b"vkGetPhysicalDeviceMemoryProperties\0", FnGetPhysicalDeviceMemoryProperties);
            let fn_get_surf_sup = inst_fn!(b"vkGetPhysicalDeviceSurfaceSupportKHR\0", FnGetPhysicalDeviceSurfaceSupportKHR);
            let fn_get_caps = inst_fn!(b"vkGetPhysicalDeviceSurfaceCapabilitiesKHR\0", FnGetPhysicalDeviceSurfaceCapabilitiesKHR);
            let fn_get_formats = inst_fn!(b"vkGetPhysicalDeviceSurfaceFormatsKHR\0", FnGetPhysicalDeviceSurfaceFormatsKHR);
            let fn_get_present_modes = inst_fn!(b"vkGetPhysicalDeviceSurfacePresentModesKHR\0", FnGetPhysicalDeviceSurfacePresentModesKHR);
            let fn_create_surface = inst_fn!(b"vkCreateWin32SurfaceKHR\0", FnCreateWin32SurfaceKHR);
            let fn_destroy_surface = inst_fn!(b"vkDestroySurfaceKHR\0", FnDestroySurfaceKHR);
            let fn_create_dev = inst_fn!(b"vkCreateDevice\0", FnCreateDevice);
            let fn_destroy_device = inst_fn!(b"vkDestroyDevice\0", FnDestroyDevice);
            let fn_get_queue = inst_fn!(b"vkGetDeviceQueue\0", FnGetDeviceQueue);
            let fn_device_wait_idle = inst_fn!(b"vkDeviceWaitIdle\0", FnDeviceWaitIdle);
            let fn_create_swapchain = inst_fn!(b"vkCreateSwapchainKHR\0", FnCreateSwapchainKHR);
            let fn_destroy_swapchain = inst_fn!(b"vkDestroySwapchainKHR\0", FnDestroySwapchainKHR);
            let fn_get_swap_images = inst_fn!(b"vkGetSwapchainImagesKHR\0", FnGetSwapchainImagesKHR);
            let fn_acquire = inst_fn!(b"vkAcquireNextImageKHR\0", FnAcquireNextImageKHR);
            let fn_present = inst_fn!(b"vkQueuePresentKHR\0", FnQueuePresentKHR);
            let fn_create_buf = inst_fn!(b"vkCreateBuffer\0", FnCreateBuffer);
            let fn_destroy_buf = inst_fn!(b"vkDestroyBuffer\0", FnDestroyBuffer);
            let fn_buf_mem_req = inst_fn!(b"vkGetBufferMemoryRequirements\0", FnGetBufferMemoryRequirements);
            let fn_bind_buf_mem = inst_fn!(b"vkBindBufferMemory\0", FnBindBufferMemory);
            let fn_create_img = inst_fn!(b"vkCreateImage\0", FnCreateImage);
            let fn_destroy_img = inst_fn!(b"vkDestroyImage\0", FnDestroyImage);
            let fn_img_mem_req = inst_fn!(b"vkGetImageMemoryRequirements\0", FnGetImageMemoryRequirements);
            let fn_bind_img_mem = inst_fn!(b"vkBindImageMemory\0", FnBindImageMemory);
            let fn_alloc_mem = inst_fn!(b"vkAllocateMemory\0", FnAllocateMemory);
            let fn_free_mem = inst_fn!(b"vkFreeMemory\0", FnFreeMemory);
            let fn_map_mem = inst_fn!(b"vkMapMemory\0", FnMapMemory);
            let fn_unmap_mem = inst_fn!(b"vkUnmapMemory\0", FnUnmapMemory);
            let fn_create_pool = inst_fn!(b"vkCreateCommandPool\0", FnCreateCommandPool);
            let fn_destroy_pool = inst_fn!(b"vkDestroyCommandPool\0", FnDestroyCommandPool);
            let fn_alloc_cmds = inst_fn!(b"vkAllocateCommandBuffers\0", FnAllocateCommandBuffers);
            let fn_begin_cmd = inst_fn!(b"vkBeginCommandBuffer\0", FnBeginCommandBuffer);
            let fn_end_cmd = inst_fn!(b"vkEndCommandBuffer\0", FnEndCommandBuffer);
            let fn_reset_cmd = inst_fn!(b"vkResetCommandBuffer\0", FnResetCommandBuffer);
            let fn_barrier = inst_fn!(b"vkCmdPipelineBarrier\0", FnCmdPipelineBarrier);
            let fn_copy_buf_img = inst_fn!(b"vkCmdCopyBufferToImage\0", FnCmdCopyBufferToImage);
            let fn_blit_img = inst_fn!(b"vkCmdBlitImage\0", FnCmdBlitImage);
            let fn_clear_img = inst_fn!(b"vkCmdClearColorImage\0", FnCmdClearColorImage);
            let fn_create_sem = inst_fn!(b"vkCreateSemaphore\0", FnCreateSemaphore);
            let fn_destroy_sem = inst_fn!(b"vkDestroySemaphore\0", FnDestroySemaphore);
            let fn_create_fence = inst_fn!(b"vkCreateFence\0", FnCreateFence);
            let fn_destroy_fence = inst_fn!(b"vkDestroyFence\0", FnDestroyFence);
            let fn_wait_fences = inst_fn!(b"vkWaitForFences\0", FnWaitForFences);
            let fn_reset_fences = inst_fn!(b"vkResetFences\0", FnResetFences);
            let fn_submit = inst_fn!(b"vkQueueSubmit\0", FnQueueSubmit);

            let fn_create_sm = load_fn::<FnCreateShaderModule>(get_iproc, instance, b"vkCreateShaderModule\0");
            let fn_destroy_sm = load_fn::<FnDestroyShaderModule>(get_iproc, instance, b"vkDestroyShaderModule\0");
            let fn_create_iv = load_fn::<FnCreateImageView>(get_iproc, instance, b"vkCreateImageView\0");
            let fn_destroy_iv = load_fn::<FnDestroyImageView>(get_iproc, instance, b"vkDestroyImageView\0");
            let fn_create_rp = load_fn::<FnCreateRenderPass>(get_iproc, instance, b"vkCreateRenderPass\0");
            let fn_destroy_rp = load_fn::<FnDestroyRenderPass>(get_iproc, instance, b"vkDestroyRenderPass\0");
            let fn_create_fb = load_fn::<FnCreateFramebuffer>(get_iproc, instance, b"vkCreateFramebuffer\0");
            let fn_destroy_fb = load_fn::<FnDestroyFramebuffer>(get_iproc, instance, b"vkDestroyFramebuffer\0");
            let fn_create_pl = load_fn::<FnCreatePipelineLayout>(get_iproc, instance, b"vkCreatePipelineLayout\0");
            let fn_destroy_pl = load_fn::<FnDestroyPipelineLayout>(get_iproc, instance, b"vkDestroyPipelineLayout\0");
            let fn_create_gp = load_fn::<FnCreateGraphicsPipelines>(get_iproc, instance, b"vkCreateGraphicsPipelines\0");
            let fn_destroy_gp = load_fn::<FnDestroyPipeline>(get_iproc, instance, b"vkDestroyPipeline\0");
            let fn_begin_rp = load_fn::<FnCmdBeginRenderPass>(get_iproc, instance, b"vkCmdBeginRenderPass\0");
            let fn_end_rp = load_fn::<FnCmdEndRenderPass>(get_iproc, instance, b"vkCmdEndRenderPass\0");
            let fn_bind_pipe = load_fn::<FnCmdBindPipeline>(get_iproc, instance, b"vkCmdBindPipeline\0");
            let fn_bind_vbuf = load_fn::<FnCmdBindVertexBuffers>(get_iproc, instance, b"vkCmdBindVertexBuffers\0");
            let fn_set_vp = load_fn::<FnCmdSetViewport>(get_iproc, instance, b"vkCmdSetViewport\0");
            let fn_set_sc = load_fn::<FnCmdSetScissor>(get_iproc, instance, b"vkCmdSetScissor\0");
            let fn_draw = load_fn::<FnCmdDraw>(get_iproc, instance, b"vkCmdDraw\0");

            let sci = VkWin32SurfaceCreateInfoKHR {
                sType: VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR,
                pNext: ptr::null(),
                flags: 0,
                hinstance: hinst,
                hwnd,
            };
            let mut surface: VkSurfaceKHR = 0;
            if fn_create_surface(instance, &sci, ptr::null(), &mut surface) != VK_SUCCESS {
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            }

            let mut dev_count = 0u32;
            fn_enum_phys(instance, &mut dev_count, ptr::null_mut());
            if dev_count == 0 {
                fn_destroy_surface(instance, surface, ptr::null());
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            }
            let mut devs = vec![0u64; dev_count as usize];
            fn_enum_phys(instance, &mut dev_count, devs.as_mut_ptr());

            let mut chosen: Option<(VkPhysicalDevice, u32)> = None;
            for pd in devs {
                let mut qf_count = 0u32;
                fn_get_qf(pd, &mut qf_count, ptr::null_mut());
                let mut qfs = vec![
                    VkQueueFamilyProperties {
                        queueFlags: 0,
                        queueCount: 0,
                        timestampValidBits: 0,
                        minImageTransferGranularity: VkExtent3D { width: 0, height: 0, depth: 0 },
                    };
                    qf_count as usize
                ];
                fn_get_qf(pd, &mut qf_count, qfs.as_mut_ptr());
                let mut caps = VkSurfaceCapabilitiesKHR::default();
                if fn_get_caps(pd, surface, &mut caps) != VK_SUCCESS {
                    continue;
                }
                if (caps.supportedUsageFlags & VK_IMAGE_USAGE_TRANSFER_DST_BIT) == 0 {
                    continue;
                }
                for (idx, qf) in qfs.iter().enumerate() {
                    if (qf.queueFlags & (VK_QUEUE_GRAPHICS_BIT | VK_QUEUE_TRANSFER_BIT)) == 0 {
                        continue;
                    }
                    let mut present_ok: VkBool32 = 0;
                    if fn_get_surf_sup(pd, idx as u32, surface, &mut present_ok) == VK_SUCCESS && present_ok != 0 {
                        chosen = Some((pd, idx as u32));
                        break;
                    }
                }
                if chosen.is_some() {
                    break;
                }
            }

            let Some((phys, qf_index)) = chosen else {
                fn_destroy_surface(instance, surface, ptr::null());
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            };

            let mut mem_props: VkPhysicalDeviceMemoryProperties = std::mem::zeroed();
            fn_get_mem(phys, &mut mem_props);

            let prio = 1.0f32;
            let qci = VkDeviceQueueCreateInfo {
                sType: VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO,
                pNext: ptr::null(),
                flags: 0,
                queueFamilyIndex: qf_index,
                queueCount: 1,
                pQueuePriorities: &prio,
            };
            let dev_exts = [b"VK_KHR_swapchain\0".as_ptr()];
            let dci = VkDeviceCreateInfo {
                sType: VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO,
                pNext: ptr::null(),
                flags: 0,
                queueCreateInfoCount: 1,
                pQueueCreateInfos: &qci,
                enabledLayerCount: 0,
                ppEnabledLayerNames: ptr::null(),
                enabledExtensionCount: dev_exts.len() as u32,
                ppEnabledExtensionNames: dev_exts.as_ptr(),
                pEnabledFeatures: ptr::null(),
            };
            let mut device: VkDevice = 0;
            if fn_create_dev(phys, &dci, ptr::null(), &mut device) != VK_SUCCESS {
                fn_destroy_surface(instance, surface, ptr::null());
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            }
            let mut queue: VkQueue = 0;
            fn_get_queue(device, qf_index, 0, &mut queue);

            let cpci = VkCommandPoolCreateInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO,
                pNext: ptr::null(),
                flags: VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT,
                queueFamilyIndex: qf_index,
            };
            let mut cmd_pool: VkCommandPool = 0;
            if fn_create_pool(device, &cpci, ptr::null(), &mut cmd_pool) != VK_SUCCESS {
                fn_destroy_device(device, ptr::null());
                fn_destroy_surface(instance, surface, ptr::null());
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            }
            let cbai = VkCommandBufferAllocateInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO,
                pNext: ptr::null(),
                commandPool: cmd_pool,
                level: 0,
                commandBufferCount: MAX_IN_FLIGHT as u32,
            };
            let mut cmd_bufs = [0u64; MAX_IN_FLIGHT];
            if fn_alloc_cmds(device, &cbai, cmd_bufs.as_mut_ptr()) != VK_SUCCESS {
                fn_destroy_pool(device, cmd_pool, ptr::null());
                fn_destroy_device(device, ptr::null());
                fn_destroy_surface(instance, surface, ptr::null());
                fn_destroy_instance(instance, ptr::null());
                FreeLibrary(lib);
                return None;
            }

            let sem_ci = VkSemaphoreCreateInfo {
                sType: VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO,
                pNext: ptr::null(),
                flags: 0,
            };
            let fence_ci = VkFenceCreateInfo {
                sType: VK_STRUCTURE_TYPE_FENCE_CREATE_INFO,
                pNext: ptr::null(),
                flags: VK_FENCE_CREATE_SIGNALED_BIT,
            };
            let mut img_avail = [0u64; MAX_IN_FLIGHT];
            let mut fences = [0u64; MAX_IN_FLIGHT];
            for i in 0..MAX_IN_FLIGHT {
                if fn_create_sem(device, &sem_ci, ptr::null(), &mut img_avail[i]) != VK_SUCCESS
                    || fn_create_fence(device, &fence_ci, ptr::null(), &mut fences[i]) != VK_SUCCESS
                {
                    for s in img_avail { if s != 0 { fn_destroy_sem(device, s, ptr::null()); } }
                    for f in fences { if f != 0 { fn_destroy_fence(device, f, ptr::null()); } }
                    fn_destroy_pool(device, cmd_pool, ptr::null());
                    fn_destroy_device(device, ptr::null());
                    fn_destroy_surface(instance, surface, ptr::null());
                    fn_destroy_instance(instance, ptr::null());
                    FreeLibrary(lib);
                    return None;
                }
            }

            let mut vp = VulkanPresenter {
                lib,
                instance,
                phys,
                device,
                queue,
                surface,
                swapchain: 0,
                swap_images: Vec::new(),
                render_done_sems: Vec::new(),
                swap_extent: VkExtent2D { width: width.max(1) as u32, height: height.max(1) as u32 },
                swap_format: VK_FORMAT_B8G8R8A8_UNORM,
                vsync: false,
                dirty_swapchain: false,
                frame_slot: 0,
                staging_buf: 0,
                staging_mem: 0,
                staging_ptr: ptr::null_mut(),
                staging_w: 0,
                staging_h: 0,
                gpu_img: 0,
                gpu_mem: 0,
                cmd_pool,
                cmd_bufs,
                img_avail,
                fences,
                fn_destroy_instance,
                fn_get_caps,
                fn_get_formats,
                fn_get_present_modes,
                fn_destroy_surface,
                fn_destroy_device,
                fn_device_wait_idle,
                fn_create_swapchain,
                fn_destroy_swapchain,
                fn_get_swap_images,
                fn_acquire,
                fn_present,
                fn_create_buf,
                fn_destroy_buf,
                fn_buf_mem_req,
                fn_bind_buf_mem,
                fn_create_img,
                fn_destroy_img,
                fn_img_mem_req,
                fn_bind_img_mem,
                fn_alloc_mem,
                fn_free_mem,
                fn_map_mem,
                fn_unmap_mem,
                fn_destroy_pool,
                fn_begin_cmd,
                fn_end_cmd,
                fn_reset_cmd,
                fn_barrier,
                fn_copy_buf_img,
                fn_blit_img,
                fn_clear_img,
                fn_create_sem,
                fn_destroy_sem,
                fn_destroy_fence,
                fn_wait_fences,
                fn_reset_fences,
                fn_submit,
                mem_props,
                gpu3d_enabled: false,
                swap_views: Vec::new(),
                depth_img: 0,
                depth_mem: 0,
                depth_view: 0,
                render_pass: 0,
                pipe_layout: 0,
                pipeline: 0,
                framebuffers: Vec::new(),
                vbuf: 0,
                vbuf_mem: 0,
                vbuf_ptr: ptr::null_mut(),
                vbuf_cap: 0,
                pending_verts: Vec::new(),
                fn_create_sm,
                fn_destroy_sm,
                fn_create_iv,
                fn_destroy_iv,
                fn_create_rp,
                fn_destroy_rp,
                fn_create_fb,
                fn_destroy_fb,
                fn_create_pl,
                fn_destroy_pl,
                fn_create_gp,
                fn_destroy_gp,
                fn_begin_rp,
                fn_end_rp,
                fn_bind_pipe,
                fn_bind_vbuf,
                fn_set_vp,
                fn_set_sc,
                fn_draw,
            };

            if !vp.recreate_swapchain(width.max(1) as u32, height.max(1) as u32) {
                return None;
            }
            if !vp.ensure_staging(width.max(1), height.max(1)) {
                return None;
            }
            Some(vp)
        }
    }

    pub fn set_vsync(&mut self, vsync: bool) {
        if self.vsync != vsync {
            self.vsync = vsync;
            self.dirty_swapchain = true;
        }
    }

    pub fn queue_3d_triangles(&mut self, verts: &[GpuVertex]) {
        if self.gpu3d_enabled && !verts.is_empty() {
            self.pending_verts.extend_from_slice(verts);
        }
    }

    pub fn has_gpu_3d(&self) -> bool {
        self.gpu3d_enabled
    }

    unsafe fn destroy_3d_targets(&mut self) {
        if let Some(f) = self.fn_destroy_fb {
            for fb in self.framebuffers.drain(..) {
                if fb != 0 { f(self.device, fb, ptr::null()); }
            }
        }
        if let Some(f) = self.fn_destroy_iv {
            for iv in self.swap_views.drain(..) {
                if iv != 0 { f(self.device, iv, ptr::null()); }
            }
            if self.depth_view != 0 {
                f(self.device, self.depth_view, ptr::null());
                self.depth_view = 0;
            }
        }
        if self.depth_img != 0 {
            (self.fn_destroy_img)(self.device, self.depth_img, ptr::null());
            self.depth_img = 0;
        }
        if self.depth_mem != 0 {
            (self.fn_free_mem)(self.device, self.depth_mem, ptr::null());
            self.depth_mem = 0;
        }
        if let Some(f) = self.fn_destroy_gp {
            if self.pipeline != 0 {
                f(self.device, self.pipeline, ptr::null());
                self.pipeline = 0;
            }
        }
        if let Some(f) = self.fn_destroy_pl {
            if self.pipe_layout != 0 {
                f(self.device, self.pipe_layout, ptr::null());
                self.pipe_layout = 0;
            }
        }
        if let Some(f) = self.fn_destroy_rp {
            if self.render_pass != 0 {
                f(self.device, self.render_pass, ptr::null());
                self.render_pass = 0;
            }
        }
        self.gpu3d_enabled = false;
    }

    unsafe fn destroy_vbuf(&mut self) {
        if !self.vbuf_ptr.is_null() && self.vbuf_mem != 0 {
            (self.fn_unmap_mem)(self.device, self.vbuf_mem);
            self.vbuf_ptr = ptr::null_mut();
        }
        if self.vbuf != 0 {
            (self.fn_destroy_buf)(self.device, self.vbuf, ptr::null());
            self.vbuf = 0;
        }
        if self.vbuf_mem != 0 {
            (self.fn_free_mem)(self.device, self.vbuf_mem, ptr::null());
            self.vbuf_mem = 0;
        }
        self.vbuf_cap = 0;
    }

    unsafe fn ensure_vbuf(&mut self, needed: usize) -> bool {
        if needed <= self.vbuf_cap && self.vbuf != 0 && !self.vbuf_ptr.is_null() {
            return true;
        }
        self.destroy_vbuf();
        let cap = needed.max(1024).next_power_of_two();
        let size = (cap * std::mem::size_of::<GpuVertex>()) as VkDeviceSize;
        let bci = VkBufferCreateInfo {
            sType: VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
            pNext: ptr::null(),
            flags: 0,
            size,
            usage: vulkan3d::VBUF_USAGE,
            sharingMode: VK_SHARING_MODE_EXCLUSIVE,
            queueFamilyIndexCount: 0,
            pQueueFamilyIndices: ptr::null(),
        };
        if (self.fn_create_buf)(self.device, &bci, ptr::null(), &mut self.vbuf) != VK_SUCCESS {
            return false;
        }
        let mut req = VkMemoryRequirements::default();
        (self.fn_buf_mem_req)(self.device, self.vbuf, &mut req);
        let Some(mt) = find_mem_type(
            &self.mem_props,
            req.memoryTypeBits,
            VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
        ) else {
            self.destroy_vbuf();
            return false;
        };
        let mai = VkMemoryAllocateInfo {
            sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            pNext: ptr::null(),
            allocationSize: req.size,
            memoryTypeIndex: mt,
        };
        if (self.fn_alloc_mem)(self.device, &mai, ptr::null(), &mut self.vbuf_mem) != VK_SUCCESS {
            self.destroy_vbuf();
            return false;
        }
        if (self.fn_bind_buf_mem)(self.device, self.vbuf, self.vbuf_mem, 0) != VK_SUCCESS {
            self.destroy_vbuf();
            return false;
        }
        let mut mapped: *mut c_void = ptr::null_mut();
        if (self.fn_map_mem)(self.device, self.vbuf_mem, 0, size, 0, &mut mapped) != VK_SUCCESS {
            self.destroy_vbuf();
            return false;
        }
        self.vbuf_ptr = mapped as *mut GpuVertex;
        self.vbuf_cap = cap;
        true
    }

    unsafe fn build_3d_targets(&mut self, extent: VkExtent2D, format: i32) {
        let (Some(c_sm), Some(d_sm), Some(c_iv), Some(c_rp), Some(c_fb), Some(c_pl), Some(c_gp)) = (
            self.fn_create_sm, self.fn_destroy_sm, self.fn_create_iv,
            self.fn_create_rp, self.fn_create_fb, self.fn_create_pl, self.fn_create_gp,
        ) else { return; };

        let Some((rp, pl, gp)) = vulkan3d::build_pipeline(self.device, format, c_sm, d_sm, c_rp, c_pl, c_gp) else {
            return;
        };
        self.render_pass = rp;
        self.pipe_layout = pl;
        self.pipeline = gp;

        // Depth image
        let dci = VkImageCreateInfo {
            sType: VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
            pNext: ptr::null(),
            flags: 0,
            imageType: VK_IMAGE_TYPE_2D,
            format: vulkan3d::DEPTH_FORMAT,
            extent: VkExtent3D { width: extent.width, height: extent.height, depth: 1 },
            mipLevels: 1,
            arrayLayers: 1,
            samples: VK_SAMPLE_COUNT_1_BIT,
            tiling: VK_IMAGE_TILING_OPTIMAL,
            usage: vulkan3d::DEPTH_USAGE,
            sharingMode: VK_SHARING_MODE_EXCLUSIVE,
            queueFamilyIndexCount: 0,
            pQueueFamilyIndices: ptr::null(),
            initialLayout: VK_IMAGE_LAYOUT_UNDEFINED,
        };
        if (self.fn_create_img)(self.device, &dci, ptr::null(), &mut self.depth_img) != VK_SUCCESS {
            self.destroy_3d_targets();
            return;
        }
        let mut req = VkMemoryRequirements::default();
        (self.fn_img_mem_req)(self.device, self.depth_img, &mut req);
        let Some(mt) = find_mem_type(&self.mem_props, req.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
            .or_else(|| find_mem_type(&self.mem_props, req.memoryTypeBits, 0))
        else {
            self.destroy_3d_targets();
            return;
        };
        let mai = VkMemoryAllocateInfo {
            sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            pNext: ptr::null(),
            allocationSize: req.size,
            memoryTypeIndex: mt,
        };
        if (self.fn_alloc_mem)(self.device, &mai, ptr::null(), &mut self.depth_mem) != VK_SUCCESS
            || (self.fn_bind_img_mem)(self.device, self.depth_img, self.depth_mem, 0) != VK_SUCCESS
        {
            self.destroy_3d_targets();
            return;
        }
        let dv_ci = VkImageViewCreateInfo {
            sType: 15, pNext: ptr::null(), flags: 0, image: self.depth_img, viewType: 1,
            format: vulkan3d::DEPTH_FORMAT,
            components: VkComponentMapping { r: 0, g: 0, b: 0, a: 0 },
            subresourceRange: V3dRange { aspectMask: vulkan3d::ASPECT_DEPTH, baseMipLevel: 0, levelCount: 1, baseArrayLayer: 0, layerCount: 1 },
        };
        if c_iv(self.device, &dv_ci, ptr::null(), &mut self.depth_view) != VK_SUCCESS {
            self.destroy_3d_targets();
            return;
        }
        for &img in &self.swap_images {
            let iv_ci = VkImageViewCreateInfo {
                sType: 15, pNext: ptr::null(), flags: 0, image: img, viewType: 1, format,
                components: VkComponentMapping { r: 0, g: 0, b: 0, a: 0 },
                subresourceRange: V3dRange { aspectMask: vulkan3d::ASPECT_COLOR, baseMipLevel: 0, levelCount: 1, baseArrayLayer: 0, layerCount: 1 },
            };
            let mut iv: u64 = 0;
            if c_iv(self.device, &iv_ci, ptr::null(), &mut iv) != VK_SUCCESS {
                self.destroy_3d_targets();
                return;
            }
            self.swap_views.push(iv);
            let atts = [iv, self.depth_view];
            let fb_ci = VkFramebufferCreateInfo {
                sType: 37, pNext: ptr::null(), flags: 0, renderPass: self.render_pass,
                attachmentCount: 2, pAttachments: atts.as_ptr(),
                width: extent.width, height: extent.height, layers: 1,
            };
            let mut fb: u64 = 0;
            if c_fb(self.device, &fb_ci, ptr::null(), &mut fb) != VK_SUCCESS {
                self.destroy_3d_targets();
                return;
            }
            self.framebuffers.push(fb);
        }
        self.gpu3d_enabled = true;
    }

    unsafe fn destroy_render_sems(&mut self) {
        for s in self.render_done_sems.drain(..) {
            if s != 0 {
                (self.fn_destroy_sem)(self.device, s, ptr::null());
            }
        }
    }

    unsafe fn recreate_swapchain(&mut self, cw: u32, ch: u32) -> bool {
        if cw == 0 || ch == 0 {
            return false;
        }
        (self.fn_device_wait_idle)(self.device);
        let mut caps = VkSurfaceCapabilitiesKHR::default();
        if (self.fn_get_caps)(self.phys, self.surface, &mut caps) != VK_SUCCESS {
            return false;
        }
        let extent = if caps.currentExtent.width != u32::MAX {
            caps.currentExtent
        } else {
            VkExtent2D {
                width: cw.clamp(caps.minImageExtent.width, caps.maxImageExtent.width),
                height: ch.clamp(caps.minImageExtent.height, caps.maxImageExtent.height),
            }
        };
        if extent.width == 0 || extent.height == 0 {
            return false;
        }

        let mut fmt_count = 0u32;
        (self.fn_get_formats)(self.phys, self.surface, &mut fmt_count, ptr::null_mut());
        if fmt_count == 0 {
            return false;
        }
        let mut formats = vec![VkSurfaceFormatKHR::default(); fmt_count as usize];
        (self.fn_get_formats)(self.phys, self.surface, &mut fmt_count, formats.as_mut_ptr());
        let chosen_fmt = formats
            .iter()
            .copied()
            .find(|f| f.format == VK_FORMAT_B8G8R8A8_UNORM && f.colorSpace == VK_COLOR_SPACE_SRGB_NONLINEAR_KHR)
            .or_else(|| formats.iter().copied().find(|f| f.format == VK_FORMAT_B8G8R8A8_SRGB))
            .unwrap_or(formats[0]);

        let mut pm_count = 0u32;
        (self.fn_get_present_modes)(self.phys, self.surface, &mut pm_count, ptr::null_mut());
        let mut modes = vec![VK_PRESENT_MODE_FIFO_KHR; pm_count as usize];
        if pm_count > 0 {
            (self.fn_get_present_modes)(self.phys, self.surface, &mut pm_count, modes.as_mut_ptr());
        }
        let present_mode = if self.vsync {
            VK_PRESENT_MODE_FIFO_KHR
        } else if modes.contains(&VK_PRESENT_MODE_MAILBOX_KHR) {
            VK_PRESENT_MODE_MAILBOX_KHR
        } else if modes.contains(&VK_PRESENT_MODE_IMMEDIATE_KHR) {
            VK_PRESENT_MODE_IMMEDIATE_KHR
        } else {
            VK_PRESENT_MODE_FIFO_KHR
        };

        let mut min_images = caps.minImageCount + 1;
        if caps.maxImageCount > 0 && min_images > caps.maxImageCount {
            min_images = caps.maxImageCount;
        }

        let old = self.swapchain;
        let can_color_att = (caps.supportedUsageFlags & vulkan3d::COLOR_ATTACHMENT_USAGE) != 0;
        let usage = if can_color_att {
            VK_IMAGE_USAGE_TRANSFER_DST_BIT | vulkan3d::COLOR_ATTACHMENT_USAGE
        } else {
            VK_IMAGE_USAGE_TRANSFER_DST_BIT
        };
        self.destroy_3d_targets();
        let sci = VkSwapchainCreateInfoKHR {
            sType: VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR,
            pNext: ptr::null(),
            flags: 0,
            surface: self.surface,
            minImageCount: min_images,
            imageFormat: chosen_fmt.format,
            imageColorSpace: chosen_fmt.colorSpace,
            imageExtent: extent,
            imageArrayLayers: 1,
            imageUsage: usage,
            imageSharingMode: VK_SHARING_MODE_EXCLUSIVE,
            queueFamilyIndexCount: 0,
            pQueueFamilyIndices: ptr::null(),
            preTransform: caps.currentTransform,
            compositeAlpha: VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR,
            presentMode: present_mode,
            clipped: 1,
            oldSwapchain: old,
        };
        let mut new_swap: VkSwapchainKHR = 0;
        if (self.fn_create_swapchain)(self.device, &sci, ptr::null(), &mut new_swap) != VK_SUCCESS {
            return false;
        }
        if old != 0 {
            (self.fn_destroy_swapchain)(self.device, old, ptr::null());
        }
        self.swapchain = new_swap;
        self.swap_extent = extent;
        self.swap_format = chosen_fmt.format;
        self.dirty_swapchain = false;

        let mut img_count = 0u32;
        (self.fn_get_swap_images)(self.device, self.swapchain, &mut img_count, ptr::null_mut());
        self.swap_images.resize(img_count as usize, 0);
        (self.fn_get_swap_images)(self.device, self.swapchain, &mut img_count, self.swap_images.as_mut_ptr());

        self.destroy_render_sems();
        let sem_ci = VkSemaphoreCreateInfo {
            sType: VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO,
            pNext: ptr::null(),
            flags: 0,
        };
        for _ in 0..img_count {
            let mut s: VkSemaphore = 0;
            if (self.fn_create_sem)(self.device, &sem_ci, ptr::null(), &mut s) != VK_SUCCESS {
                return false;
            }
            self.render_done_sems.push(s);
        }
        if can_color_att {
            self.build_3d_targets(extent, chosen_fmt.format);
        }
        true
    }

    unsafe fn destroy_staging(&mut self) {
        if !self.staging_ptr.is_null() && self.staging_mem != 0 {
            (self.fn_unmap_mem)(self.device, self.staging_mem);
            self.staging_ptr = ptr::null_mut();
        }
        if self.staging_buf != 0 {
            (self.fn_destroy_buf)(self.device, self.staging_buf, ptr::null());
            self.staging_buf = 0;
        }
        if self.staging_mem != 0 {
            (self.fn_free_mem)(self.device, self.staging_mem, ptr::null());
            self.staging_mem = 0;
        }
        if self.gpu_img != 0 {
            (self.fn_destroy_img)(self.device, self.gpu_img, ptr::null());
            self.gpu_img = 0;
        }
        if self.gpu_mem != 0 {
            (self.fn_free_mem)(self.device, self.gpu_mem, ptr::null());
            self.gpu_mem = 0;
        }
        self.staging_w = 0;
        self.staging_h = 0;
    }

    unsafe fn ensure_staging(&mut self, w: usize, h: usize) -> bool {
        if self.staging_w == w && self.staging_h == h && self.staging_buf != 0 && self.gpu_img != 0 {
            return true;
        }
        (self.fn_device_wait_idle)(self.device);
        self.destroy_staging();

        let size = (w * h * 4) as VkDeviceSize;
        let bci = VkBufferCreateInfo {
            sType: VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO,
            pNext: ptr::null(),
            flags: 0,
            size,
            usage: VK_BUFFER_USAGE_TRANSFER_SRC_BIT,
            sharingMode: VK_SHARING_MODE_EXCLUSIVE,
            queueFamilyIndexCount: 0,
            pQueueFamilyIndices: ptr::null(),
        };
        if (self.fn_create_buf)(self.device, &bci, ptr::null(), &mut self.staging_buf) != VK_SUCCESS {
            return false;
        }
        let mut req = VkMemoryRequirements::default();
        (self.fn_buf_mem_req)(self.device, self.staging_buf, &mut req);
        let Some(mt) = find_mem_type(
            &self.mem_props,
            req.memoryTypeBits,
            VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT,
        ) else {
            self.destroy_staging();
            return false;
        };
        let mai = VkMemoryAllocateInfo {
            sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            pNext: ptr::null(),
            allocationSize: req.size,
            memoryTypeIndex: mt,
        };
        if (self.fn_alloc_mem)(self.device, &mai, ptr::null(), &mut self.staging_mem) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        if (self.fn_bind_buf_mem)(self.device, self.staging_buf, self.staging_mem, 0) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        let mut mapped: *mut c_void = ptr::null_mut();
        if (self.fn_map_mem)(self.device, self.staging_mem, 0, size, 0, &mut mapped) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        self.staging_ptr = mapped as *mut u32;

        let ici = VkImageCreateInfo {
            sType: VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO,
            pNext: ptr::null(),
            flags: 0,
            imageType: VK_IMAGE_TYPE_2D,
            format: VK_FORMAT_B8G8R8A8_UNORM,
            extent: VkExtent3D { width: w as u32, height: h as u32, depth: 1 },
            mipLevels: 1,
            arrayLayers: 1,
            samples: VK_SAMPLE_COUNT_1_BIT,
            tiling: VK_IMAGE_TILING_OPTIMAL,
            usage: VK_IMAGE_USAGE_TRANSFER_SRC_BIT | VK_IMAGE_USAGE_TRANSFER_DST_BIT,
            sharingMode: VK_SHARING_MODE_EXCLUSIVE,
            queueFamilyIndexCount: 0,
            pQueueFamilyIndices: ptr::null(),
            initialLayout: VK_IMAGE_LAYOUT_UNDEFINED,
        };
        if (self.fn_create_img)(self.device, &ici, ptr::null(), &mut self.gpu_img) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        let mut ireq = VkMemoryRequirements::default();
        (self.fn_img_mem_req)(self.device, self.gpu_img, &mut ireq);
        let imt = find_mem_type(&self.mem_props, ireq.memoryTypeBits, VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
            .or_else(|| find_mem_type(&self.mem_props, ireq.memoryTypeBits, 0));
        let Some(imt) = imt else {
            self.destroy_staging();
            return false;
        };
        let imai = VkMemoryAllocateInfo {
            sType: VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO,
            pNext: ptr::null(),
            allocationSize: ireq.size,
            memoryTypeIndex: imt,
        };
        if (self.fn_alloc_mem)(self.device, &imai, ptr::null(), &mut self.gpu_mem) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        if (self.fn_bind_img_mem)(self.device, self.gpu_img, self.gpu_mem, 0) != VK_SUCCESS {
            self.destroy_staging();
            return false;
        }
        self.staging_w = w;
        self.staging_h = h;
        true
    }

    pub fn present(&mut self, fb: &Framebuffer, cw: i32, ch: i32, _view: (i32, i32, i32, i32)) {
        if cw <= 1 || ch <= 1 || fb.w == 0 || fb.h == 0 {
            return;
        }
        unsafe {
            if self.dirty_swapchain
                || self.swap_extent.width != cw as u32
                || self.swap_extent.height != ch as u32
            {
                if !self.recreate_swapchain(cw as u32, ch as u32) {
                    return;
                }
            }
            if !self.ensure_staging(fb.w, fb.h) {
                return;
            }

            let slot = self.frame_slot;
            let fence = self.fences[slot];
            let avail_sem = self.img_avail[slot];
            let cmd = self.cmd_bufs[slot];

            (self.fn_wait_fences)(self.device, 1, &fence, 1, u64::MAX);

            let mut img_idx: u32 = 0;
            let acq = (self.fn_acquire)(self.device, self.swapchain, u64::MAX, avail_sem, 0, &mut img_idx);
            if acq == VK_ERROR_OUT_OF_DATE_KHR {
                self.recreate_swapchain(cw as u32, ch as u32);
                return;
            }
            if acq != VK_SUCCESS && acq != VK_SUBOPTIMAL_KHR {
                return;
            }
            let done_sem = self.render_done_sems[img_idx as usize];
            (self.fn_reset_fences)(self.device, 1, &fence);

            // Always recompute letterbox against the ACTUAL swapchain extent so
            // resize / maximize / fullscreen transitions never leave stale black bars.
            let sw = self.swap_extent.width as i32;
            let sh = self.swap_extent.height as i32;
            let (dx, dy, dw, dh) = super::present::letterbox(fb.w as f32, fb.h as f32, sw as f32, sh as f32);

            ptr::copy_nonoverlapping(fb.px.as_ptr(), self.staging_ptr, fb.px.len());

            (self.fn_reset_cmd)(cmd, 0);
            let bi = VkCommandBufferBeginInfo {
                sType: VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO,
                pNext: ptr::null(),
                flags: VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT,
                pInheritanceInfo: ptr::null(),
            };
            (self.fn_begin_cmd)(cmd, &bi);

            let subrange = VkImageSubresourceRange {
                aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                baseMipLevel: 0,
                levelCount: 1,
                baseArrayLayer: 0,
                layerCount: 1,
            };
            let sublayers = VkImageSubresourceLayers {
                aspectMask: VK_IMAGE_ASPECT_COLOR_BIT,
                mipLevel: 0,
                baseArrayLayer: 0,
                layerCount: 1,
            };

            let swap_img = self.swap_images[img_idx as usize];
            let barriers_pre = [
                VkImageMemoryBarrier {
                    sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                    pNext: ptr::null(),
                    srcAccessMask: 0,
                    dstAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                    oldLayout: VK_IMAGE_LAYOUT_UNDEFINED,
                    newLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    image: self.gpu_img,
                    subresourceRange: subrange,
                },
                VkImageMemoryBarrier {
                    sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                    pNext: ptr::null(),
                    srcAccessMask: 0,
                    dstAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                    oldLayout: VK_IMAGE_LAYOUT_UNDEFINED,
                    newLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    image: swap_img,
                    subresourceRange: subrange,
                },
            ];
            (self.fn_barrier)(
                cmd,
                VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                2,
                barriers_pre.as_ptr(),
            );

            let region = VkBufferImageCopy {
                bufferOffset: 0,
                bufferRowLength: 0,
                bufferImageHeight: 0,
                imageSubresource: sublayers,
                imageOffset: VkOffset3D { x: 0, y: 0, z: 0 },
                imageExtent: VkExtent3D { width: fb.w as u32, height: fb.h as u32, depth: 1 },
            };
            (self.fn_copy_buf_img)(
                cmd,
                self.staging_buf,
                self.gpu_img,
                VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                1,
                &region,
            );

            let to_src = VkImageMemoryBarrier {
                sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                pNext: ptr::null(),
                srcAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                dstAccessMask: VK_ACCESS_TRANSFER_READ_BIT,
                oldLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                newLayout: VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                image: self.gpu_img,
                subresourceRange: subrange,
            };
            (self.fn_barrier)(
                cmd,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                VK_PIPELINE_STAGE_TRANSFER_BIT,
                0,
                0,
                ptr::null(),
                0,
                ptr::null(),
                1,
                &to_src,
            );

            // Always clear the entire swapchain image cleanly before blitting when letterboxed
            // (and whenever extent differs from fb size) so no stale/garbage pixels ever appear.
            if dx != 0 || dy != 0 || dw != sw || dh != sh {
                let clear = VkClearColorValue { float32: [0.0, 0.0, 0.0, 1.0] };
                (self.fn_clear_img)(
                    cmd,
                    swap_img,
                    VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    &clear,
                    1,
                    &subrange,
                );
                let after_clear = VkImageMemoryBarrier {
                    sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                    pNext: ptr::null(),
                    srcAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                    dstAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                    oldLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    newLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    image: swap_img,
                    subresourceRange: subrange,
                };
                (self.fn_barrier)(
                    cmd,
                    VK_PIPELINE_STAGE_TRANSFER_BIT,
                    VK_PIPELINE_STAGE_TRANSFER_BIT,
                    0,
                    0,
                    ptr::null(),
                    0,
                    ptr::null(),
                    1,
                    &after_clear,
                );
            }

            if dw > 0 && dh > 0 {
                let x0 = dx.clamp(0, sw);
                let y0 = dy.clamp(0, sh);
                let x1 = (dx + dw).clamp(0, sw);
                let y1 = (dy + dh).clamp(0, sh);
                if x1 > x0 && y1 > y0 {
                    let filter = if dw == fb.w as i32 && dh == fb.h as i32 {
                        VK_FILTER_NEAREST
                    } else {
                        VK_FILTER_LINEAR
                    };
                    let blit = VkImageBlit {
                        srcSubresource: sublayers,
                        srcOffsets: [
                            VkOffset3D { x: 0, y: 0, z: 0 },
                            VkOffset3D { x: fb.w as i32, y: fb.h as i32, z: 1 },
                        ],
                        dstSubresource: sublayers,
                        dstOffsets: [
                            VkOffset3D { x: x0, y: y0, z: 0 },
                            VkOffset3D { x: x1, y: y1, z: 1 },
                        ],
                    };
                    (self.fn_blit_img)(
                        cmd,
                        self.gpu_img,
                        VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL,
                        swap_img,
                        VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                        1,
                        &blit,
                        filter,
                    );
                }
            }

            let drew_3d = if self.gpu3d_enabled && !self.pending_verts.is_empty() && dw > 0 && dh > 0 {
                let count = self.pending_verts.len();
                if self.ensure_vbuf(count) {
                    ptr::copy_nonoverlapping(self.pending_verts.as_ptr(), self.vbuf_ptr, count);
                    if let (Some(brp), Some(erp), Some(bp), Some(bv), Some(svp), Some(ssc), Some(dr)) = (
                        self.fn_begin_rp, self.fn_end_rp, self.fn_bind_pipe,
                        self.fn_bind_vbuf, self.fn_set_vp, self.fn_set_sc, self.fn_draw,
                    ) {
                        let clears = [
                            VkClearValue { color: [0.0, 0.0, 0.0, 1.0] },
                            VkClearValue { depthStencil: VkClearDepthStencilValue { depth: 1.0, stencil: 0 } },
                        ];
                        let rpbi = VkRenderPassBeginInfo {
                            sType: 43,
                            pNext: ptr::null(),
                            renderPass: self.render_pass,
                            framebuffer: self.framebuffers[img_idx as usize],
                            renderArea: VkRect2D { offset: [0, 0], extent: [sw as u32, sh as u32] },
                            clearValueCount: 2,
                            pClearValues: clears.as_ptr(),
                        };
                        brp(cmd, &rpbi, 0);
                        bp(cmd, 0, self.pipeline);
                        let off = 0u64;
                        bv(cmd, 0, 1, &self.vbuf, &off);
                        let x0 = dx.clamp(0, sw) as f32;
                        let y0 = dy.clamp(0, sh) as f32;
                        let vw = dw.clamp(1, sw) as f32;
                        let vh = dh.clamp(1, sh) as f32;
                        let vp = VkViewport { x: x0, y: y0, width: vw, height: vh, minDepth: 0.0, maxDepth: 1.0 };
                        svp(cmd, 0, 1, &vp);
                        let sc = VkRect2D { offset: [x0 as i32, y0 as i32], extent: [vw as u32, vh as u32] };
                        ssc(cmd, 0, 1, &sc);
                        dr(cmd, count as u32, 1, 0, 0);
                        erp(cmd);
                        true
                    } else {
                        false
                    }
                } else {
                    false
                }
            } else {
                false
            };
            self.pending_verts.clear();

            if !drew_3d {
                let to_present = VkImageMemoryBarrier {
                    sType: VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER,
                    pNext: ptr::null(),
                    srcAccessMask: VK_ACCESS_TRANSFER_WRITE_BIT,
                    dstAccessMask: 0,
                    oldLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
                    newLayout: VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
                    srcQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    dstQueueFamilyIndex: VK_QUEUE_FAMILY_IGNORED,
                    image: swap_img,
                    subresourceRange: subrange,
                };
                (self.fn_barrier)(
                    cmd,
                    VK_PIPELINE_STAGE_TRANSFER_BIT,
                    VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT,
                    0,
                    0,
                    ptr::null(),
                    0,
                    ptr::null(),
                    1,
                    &to_present,
                );
            }
            (self.fn_end_cmd)(cmd);

            let wait_stage = VK_PIPELINE_STAGE_TRANSFER_BIT;
            let submit = VkSubmitInfo {
                sType: VK_STRUCTURE_TYPE_SUBMIT_INFO,
                pNext: ptr::null(),
                waitSemaphoreCount: 1,
                pWaitSemaphores: &avail_sem,
                pWaitDstStageMask: &wait_stage,
                commandBufferCount: 1,
                pCommandBuffers: &cmd,
                signalSemaphoreCount: 1,
                pSignalSemaphores: &done_sem,
            };
            (self.fn_submit)(self.queue, 1, &submit, fence);

            let present = VkPresentInfoKHR {
                sType: VK_STRUCTURE_TYPE_PRESENT_INFO_KHR,
                pNext: ptr::null(),
                waitSemaphoreCount: 1,
                pWaitSemaphores: &done_sem,
                swapchainCount: 1,
                pSwapchains: &self.swapchain,
                pImageIndices: &img_idx,
                pResults: ptr::null_mut(),
            };
            let pr = (self.fn_present)(self.queue, &present);
            if pr == VK_ERROR_OUT_OF_DATE_KHR || pr == VK_SUBOPTIMAL_KHR {
                self.dirty_swapchain = true;
            }
            self.frame_slot = (slot + 1) % MAX_IN_FLIGHT;
        }
    }
}

impl Drop for VulkanPresenter {
    fn drop(&mut self) {
        unsafe {
            (self.fn_device_wait_idle)(self.device);
            self.destroy_vbuf();
            self.destroy_3d_targets();
            self.destroy_staging();
            self.destroy_render_sems();
            if self.swapchain != 0 {
                (self.fn_destroy_swapchain)(self.device, self.swapchain, ptr::null());
            }
            for f in self.fences {
                if f != 0 {
                    (self.fn_destroy_fence)(self.device, f, ptr::null());
                }
            }
            for s in self.img_avail {
                if s != 0 {
                    (self.fn_destroy_sem)(self.device, s, ptr::null());
                }
            }
            if self.cmd_pool != 0 {
                (self.fn_destroy_pool)(self.device, self.cmd_pool, ptr::null());
            }
            (self.fn_destroy_device)(self.device, ptr::null());
            (self.fn_destroy_surface)(self.instance, self.surface, ptr::null());
            (self.fn_destroy_instance)(self.instance, ptr::null());
            FreeLibrary(self.lib);
        }
    }
}
