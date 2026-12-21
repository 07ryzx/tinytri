#![allow(non_snake_case, non_camel_case_types, dead_code)]

use std::ffi::c_void;
use std::ptr;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct GpuVertex {
    pub pos: [f32; 4],
    pub color: [f32; 4],
}

/// Hand-assembled SPIR-V 1.0 vertex shader:
/// layout(location=0) in vec4 in_pos;
/// layout(location=1) in vec4 in_col;
/// layout(location=0) out vec4 out_col;
/// void main() { gl_Position = in_pos; out_col = in_col; }
pub const VERT_SPV: [u32; 94] = [
    0x07230203, 0x00010000, 0x00000000, 0x0000000F, 0x00000000, 0x00020011, 0x00000001, 0x0003000E,
    0x00000000, 0x00000001, 0x0009000F, 0x00000000, 0x0000000B, 0x6E69616D, 0x00000000, 0x00000007,
    0x00000008, 0x00000009, 0x0000000A, 0x00040047, 0x00000007, 0x0000001E, 0x00000000, 0x00040047,
    0x00000008, 0x0000001E, 0x00000001, 0x00040047, 0x00000009, 0x0000000B, 0x00000000, 0x00040047,
    0x0000000A, 0x0000001E, 0x00000000, 0x00020013, 0x00000001, 0x00030021, 0x00000002, 0x00000001,
    0x00030016, 0x00000003, 0x00000020, 0x00040017, 0x00000004, 0x00000003, 0x00000004, 0x00040020,
    0x00000005, 0x00000001, 0x00000004, 0x00040020, 0x00000006, 0x00000003, 0x00000004, 0x0004003B,
    0x00000005, 0x00000007, 0x00000001, 0x0004003B, 0x00000005, 0x00000008, 0x00000001, 0x0004003B,
    0x00000006, 0x00000009, 0x00000003, 0x0004003B, 0x00000006, 0x0000000A, 0x00000003, 0x00050036,
    0x00000001, 0x0000000B, 0x00000000, 0x00000002, 0x000200F8, 0x0000000C, 0x0004003D, 0x00000004,
    0x0000000D, 0x00000007, 0x0003003E, 0x00000009, 0x0000000D, 0x0004003D, 0x00000004, 0x0000000E,
    0x00000008, 0x0003003E, 0x0000000A, 0x0000000E, 0x000100FD, 0x00010038,
];

/// Hand-assembled SPIR-V 1.0 fragment shader:
/// layout(location=0) in vec4 in_col;
/// layout(location=0) out vec4 out_col;
/// void main() { out_col = in_col; }
pub const FRAG_SPV: [u32; 72] = [
    0x07230203, 0x00010000, 0x00000000, 0x0000000C, 0x00000000, 0x00020011, 0x00000001, 0x0003000E,
    0x00000000, 0x00000001, 0x0007000F, 0x00000004, 0x00000009, 0x6E69616D, 0x00000000, 0x00000007,
    0x00000008, 0x00030010, 0x00000009, 0x00000007, 0x00040047, 0x00000007, 0x0000001E, 0x00000000,
    0x00040047, 0x00000008, 0x0000001E, 0x00000000, 0x00020013, 0x00000001, 0x00030021, 0x00000002,
    0x00000001, 0x00030016, 0x00000003, 0x00000020, 0x00040017, 0x00000004, 0x00000003, 0x00000004,
    0x00040020, 0x00000005, 0x00000001, 0x00000004, 0x00040020, 0x00000006, 0x00000003, 0x00000004,
    0x0004003B, 0x00000005, 0x00000007, 0x00000001, 0x0004003B, 0x00000006, 0x00000008, 0x00000003,
    0x00050036, 0x00000001, 0x00000009, 0x00000000, 0x00000002, 0x000200F8, 0x0000000A, 0x0004003D,
    0x00000004, 0x0000000B, 0x00000007, 0x0003003E, 0x00000008, 0x0000000B, 0x000100FD, 0x00010038,
];

type VkDevice = u64;
type VkImage = u64;
type VkImageView = u64;
type VkRenderPass = u64;
type VkFramebuffer = u64;
type VkShaderModule = u64;
type VkPipelineLayout = u64;
type VkPipeline = u64;
type VkBuffer = u64;
type VkDeviceMemory = u64;
type VkCommandBuffer = u64;
type VkFlags = u32;
type VkResult = i32;
type VkDeviceSize = u64;

const VK_SUCCESS: VkResult = 0;
const VK_FORMAT_D32_SFLOAT: i32 = 126;
const VK_FORMAT_R32G32B32A32_SFLOAT: i32 = 109;
const VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL: i32 = 2;
const VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL: i32 = 3;
const VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL: i32 = 7;
const VK_IMAGE_LAYOUT_PRESENT_SRC_KHR: i32 = 1000001002;
const VK_IMAGE_ASPECT_COLOR_BIT: VkFlags = 0x1;
const VK_IMAGE_ASPECT_DEPTH_BIT: VkFlags = 0x2;
const VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT: VkFlags = 0x20;
const VK_BUFFER_USAGE_VERTEX_BUFFER_BIT: VkFlags = 0x80;
const VK_SHADER_STAGE_VERTEX_BIT: VkFlags = 0x1;
const VK_SHADER_STAGE_FRAGMENT_BIT: VkFlags = 0x10;

#[repr(C)]
pub struct VkShaderModuleCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub codeSize: usize,
    pub pCode: *const u32,
}

#[repr(C)]
pub struct VkComponentMapping {
    pub r: i32,
    pub g: i32,
    pub b: i32,
    pub a: i32,
}

#[repr(C)]
pub struct VkImageSubresourceRange {
    pub aspectMask: VkFlags,
    pub baseMipLevel: u32,
    pub levelCount: u32,
    pub baseArrayLayer: u32,
    pub layerCount: u32,
}

#[repr(C)]
pub struct VkImageViewCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub image: VkImage,
    pub viewType: i32,
    pub format: i32,
    pub components: VkComponentMapping,
    pub subresourceRange: VkImageSubresourceRange,
}

#[repr(C)]
pub struct VkAttachmentDescription {
    pub flags: VkFlags,
    pub format: i32,
    pub samples: VkFlags,
    pub loadOp: i32,
    pub storeOp: i32,
    pub stencilLoadOp: i32,
    pub stencilStoreOp: i32,
    pub initialLayout: i32,
    pub finalLayout: i32,
}

#[repr(C)]
pub struct VkAttachmentReference {
    pub attachment: u32,
    pub layout: i32,
}

#[repr(C)]
pub struct VkSubpassDescription {
    pub flags: VkFlags,
    pub pipelineBindPoint: i32,
    pub inputAttachmentCount: u32,
    pub pInputAttachments: *const VkAttachmentReference,
    pub colorAttachmentCount: u32,
    pub pColorAttachments: *const VkAttachmentReference,
    pub pResolveAttachments: *const VkAttachmentReference,
    pub pDepthStencilAttachment: *const VkAttachmentReference,
    pub preserveAttachmentCount: u32,
    pub pPreserveAttachments: *const u32,
}

#[repr(C)]
pub struct VkRenderPassCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub attachmentCount: u32,
    pub pAttachments: *const VkAttachmentDescription,
    pub subpassCount: u32,
    pub pSubpasses: *const VkSubpassDescription,
    pub dependencyCount: u32,
    pub pDependencies: *const c_void,
}

#[repr(C)]
pub struct VkFramebufferCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub renderPass: VkRenderPass,
    pub attachmentCount: u32,
    pub pAttachments: *const VkImageView,
    pub width: u32,
    pub height: u32,
    pub layers: u32,
}

#[repr(C)]
pub struct VkPipelineShaderStageCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub stage: VkFlags,
    pub module: VkShaderModule,
    pub pName: *const u8,
    pub pSpecializationInfo: *const c_void,
}

#[repr(C)]
pub struct VkVertexInputBindingDescription {
    pub binding: u32,
    pub stride: u32,
    pub inputRate: i32,
}

#[repr(C)]
pub struct VkVertexInputAttributeDescription {
    pub location: u32,
    pub binding: u32,
    pub format: i32,
    pub offset: u32,
}

#[repr(C)]
pub struct VkPipelineVertexInputStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub vertexBindingDescriptionCount: u32,
    pub pVertexBindingDescriptions: *const VkVertexInputBindingDescription,
    pub vertexAttributeDescriptionCount: u32,
    pub pVertexAttributeDescriptions: *const VkVertexInputAttributeDescription,
}

#[repr(C)]
pub struct VkPipelineInputAssemblyStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub topology: i32,
    pub primitiveRestartEnable: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkViewport {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub minDepth: f32,
    pub maxDepth: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkRect2D {
    pub offset: [i32; 2],
    pub extent: [u32; 2],
}

#[repr(C)]
pub struct VkPipelineViewportStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub viewportCount: u32,
    pub pViewports: *const VkViewport,
    pub scissorCount: u32,
    pub pScissors: *const VkRect2D,
}

#[repr(C)]
pub struct VkPipelineRasterizationStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub depthClampEnable: u32,
    pub rasterizerDiscardEnable: u32,
    pub polygonMode: i32,
    pub cullMode: VkFlags,
    pub frontFace: i32,
    pub depthBiasEnable: u32,
    pub depthBiasConstantFactor: f32,
    pub depthBiasClamp: f32,
    pub depthBiasSlopeFactor: f32,
    pub lineWidth: f32,
}

#[repr(C)]
pub struct VkPipelineMultisampleStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub rasterizationSamples: VkFlags,
    pub sampleShadingEnable: u32,
    pub minSampleShading: f32,
    pub pSampleMask: *const u32,
    pub alphaToCoverageEnable: u32,
    pub alphaToOneEnable: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkStencilOpState {
    pub failOp: i32,
    pub passOp: i32,
    pub depthFailOp: i32,
    pub compareOp: i32,
    pub compareMask: u32,
    pub writeMask: u32,
    pub reference: u32,
}

#[repr(C)]
pub struct VkPipelineDepthStencilStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub depthTestEnable: u32,
    pub depthWriteEnable: u32,
    pub depthCompareOp: i32,
    pub depthBoundsTestEnable: u32,
    pub stencilTestEnable: u32,
    pub front: VkStencilOpState,
    pub back: VkStencilOpState,
    pub minDepthBounds: f32,
    pub maxDepthBounds: f32,
}

#[repr(C)]
pub struct VkPipelineColorBlendAttachmentState {
    pub blendEnable: u32,
    pub srcColorBlendFactor: i32,
    pub dstColorBlendFactor: i32,
    pub colorBlendOp: i32,
    pub srcAlphaBlendFactor: i32,
    pub dstAlphaBlendFactor: i32,
    pub alphaBlendOp: i32,
    pub colorWriteMask: VkFlags,
}

#[repr(C)]
pub struct VkPipelineColorBlendStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub logicOpEnable: u32,
    pub logicOp: i32,
    pub attachmentCount: u32,
    pub pAttachments: *const VkPipelineColorBlendAttachmentState,
    pub blendConstants: [f32; 4],
}

#[repr(C)]
pub struct VkPipelineDynamicStateCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub dynamicStateCount: u32,
    pub pDynamicStates: *const i32,
}

#[repr(C)]
pub struct VkPipelineLayoutCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub setLayoutCount: u32,
    pub pSetLayouts: *const u64,
    pub pushConstantRangeCount: u32,
    pub pPushConstantRanges: *const c_void,
}

#[repr(C)]
pub struct VkGraphicsPipelineCreateInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub flags: VkFlags,
    pub stageCount: u32,
    pub pStages: *const VkPipelineShaderStageCreateInfo,
    pub pVertexInputState: *const VkPipelineVertexInputStateCreateInfo,
    pub pInputAssemblyState: *const VkPipelineInputAssemblyStateCreateInfo,
    pub pTessellationState: *const c_void,
    pub pViewportState: *const VkPipelineViewportStateCreateInfo,
    pub pRasterizationState: *const VkPipelineRasterizationStateCreateInfo,
    pub pMultisampleState: *const VkPipelineMultisampleStateCreateInfo,
    pub pDepthStencilState: *const VkPipelineDepthStencilStateCreateInfo,
    pub pColorBlendState: *const VkPipelineColorBlendStateCreateInfo,
    pub pDynamicState: *const VkPipelineDynamicStateCreateInfo,
    pub layout: VkPipelineLayout,
    pub renderPass: VkRenderPass,
    pub subpass: u32,
    pub basePipelineHandle: VkPipeline,
    pub basePipelineIndex: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union VkClearValue {
    pub color: [f32; 4],
    pub depthStencil: VkClearDepthStencilValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VkClearDepthStencilValue {
    pub depth: f32,
    pub stencil: u32,
}

#[repr(C)]
pub struct VkRenderPassBeginInfo {
    pub sType: i32,
    pub pNext: *const c_void,
    pub renderPass: VkRenderPass,
    pub framebuffer: VkFramebuffer,
    pub renderArea: VkRect2D,
    pub clearValueCount: u32,
    pub pClearValues: *const VkClearValue,
}

pub type FnCreateShaderModule = unsafe extern "system" fn(VkDevice, *const VkShaderModuleCreateInfo, *const c_void, *mut VkShaderModule) -> VkResult;
pub type FnDestroyShaderModule = unsafe extern "system" fn(VkDevice, VkShaderModule, *const c_void);
pub type FnCreateImageView = unsafe extern "system" fn(VkDevice, *const VkImageViewCreateInfo, *const c_void, *mut VkImageView) -> VkResult;
pub type FnDestroyImageView = unsafe extern "system" fn(VkDevice, VkImageView, *const c_void);
pub type FnCreateRenderPass = unsafe extern "system" fn(VkDevice, *const VkRenderPassCreateInfo, *const c_void, *mut VkRenderPass) -> VkResult;
pub type FnDestroyRenderPass = unsafe extern "system" fn(VkDevice, VkRenderPass, *const c_void);
pub type FnCreateFramebuffer = unsafe extern "system" fn(VkDevice, *const VkFramebufferCreateInfo, *const c_void, *mut VkFramebuffer) -> VkResult;
pub type FnDestroyFramebuffer = unsafe extern "system" fn(VkDevice, VkFramebuffer, *const c_void);
pub type FnCreatePipelineLayout = unsafe extern "system" fn(VkDevice, *const VkPipelineLayoutCreateInfo, *const c_void, *mut VkPipelineLayout) -> VkResult;
pub type FnDestroyPipelineLayout = unsafe extern "system" fn(VkDevice, VkPipelineLayout, *const c_void);
pub type FnCreateGraphicsPipelines = unsafe extern "system" fn(VkDevice, u64, u32, *const VkGraphicsPipelineCreateInfo, *const c_void, *mut VkPipeline) -> VkResult;
pub type FnDestroyPipeline = unsafe extern "system" fn(VkDevice, VkPipeline, *const c_void);
pub type FnCmdBeginRenderPass = unsafe extern "system" fn(VkCommandBuffer, *const VkRenderPassBeginInfo, i32);
pub type FnCmdEndRenderPass = unsafe extern "system" fn(VkCommandBuffer);
pub type FnCmdBindPipeline = unsafe extern "system" fn(VkCommandBuffer, i32, VkPipeline);
pub type FnCmdBindVertexBuffers = unsafe extern "system" fn(VkCommandBuffer, u32, u32, *const VkBuffer, *const VkDeviceSize);
pub type FnCmdSetViewport = unsafe extern "system" fn(VkCommandBuffer, u32, u32, *const VkViewport);
pub type FnCmdSetScissor = unsafe extern "system" fn(VkCommandBuffer, u32, u32, *const VkRect2D);
pub type FnCmdDraw = unsafe extern "system" fn(VkCommandBuffer, u32, u32, u32, u32);

/// Helper to build a Vulkan 3D render pass that preserves the blitted 2D background
/// and renders hardware-accelerated, depth-tested 3D triangles right on top!
pub unsafe fn build_pipeline(
    device: VkDevice,
    color_format: i32,
    fn_create_sm: FnCreateShaderModule,
    fn_destroy_sm: FnDestroyShaderModule,
    fn_create_rp: FnCreateRenderPass,
    fn_create_pl: FnCreatePipelineLayout,
    fn_create_gp: FnCreateGraphicsPipelines,
) -> Option<(VkRenderPass, VkPipelineLayout, VkPipeline)> {
    let vs_ci = VkShaderModuleCreateInfo {
        sType: 16,
        pNext: ptr::null(),
        flags: 0,
        codeSize: VERT_SPV.len() * 4,
        pCode: VERT_SPV.as_ptr(),
    };
    let mut vs: VkShaderModule = 0;
    if fn_create_sm(device, &vs_ci, ptr::null(), &mut vs) != VK_SUCCESS {
        return None;
    }
    let fs_ci = VkShaderModuleCreateInfo {
        sType: 16,
        pNext: ptr::null(),
        flags: 0,
        codeSize: FRAG_SPV.len() * 4,
        pCode: FRAG_SPV.as_ptr(),
    };
    let mut fs: VkShaderModule = 0;
    if fn_create_sm(device, &fs_ci, ptr::null(), &mut fs) != VK_SUCCESS {
        fn_destroy_sm(device, vs, ptr::null());
        return None;
    }

    let attachments = [
        VkAttachmentDescription {
            flags: 0,
            format: color_format,
            samples: 1,
            loadOp: 0,  // LOAD (keep the 2D blit!)
            storeOp: 0, // STORE
            stencilLoadOp: 2,
            stencilStoreOp: 1,
            initialLayout: VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL,
            finalLayout: VK_IMAGE_LAYOUT_PRESENT_SRC_KHR,
        },
        VkAttachmentDescription {
            flags: 0,
            format: VK_FORMAT_D32_SFLOAT,
            samples: 1,
            loadOp: 1,  // CLEAR
            storeOp: 1, // DONT_CARE
            stencilLoadOp: 2,
            stencilStoreOp: 1,
            initialLayout: 0, // UNDEFINED
            finalLayout: VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL,
        },
    ];
    let color_ref = VkAttachmentReference { attachment: 0, layout: VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL };
    let depth_ref = VkAttachmentReference { attachment: 1, layout: VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL };
    let subpass = VkSubpassDescription {
        flags: 0,
        pipelineBindPoint: 0,
        inputAttachmentCount: 0,
        pInputAttachments: ptr::null(),
        colorAttachmentCount: 1,
        pColorAttachments: &color_ref,
        pResolveAttachments: ptr::null(),
        pDepthStencilAttachment: &depth_ref,
        preserveAttachmentCount: 0,
        pPreserveAttachments: ptr::null(),
    };
    let rp_ci = VkRenderPassCreateInfo {
        sType: 38,
        pNext: ptr::null(),
        flags: 0,
        attachmentCount: 2,
        pAttachments: attachments.as_ptr(),
        subpassCount: 1,
        pSubpasses: &subpass,
        dependencyCount: 0,
        pDependencies: ptr::null(),
    };
    let mut rp: VkRenderPass = 0;
    if fn_create_rp(device, &rp_ci, ptr::null(), &mut rp) != VK_SUCCESS {
        fn_destroy_sm(device, vs, ptr::null());
        fn_destroy_sm(device, fs, ptr::null());
        return None;
    }

    let pl_ci = VkPipelineLayoutCreateInfo {
        sType: 30,
        pNext: ptr::null(),
        flags: 0,
        setLayoutCount: 0,
        pSetLayouts: ptr::null(),
        pushConstantRangeCount: 0,
        pPushConstantRanges: ptr::null(),
    };
    let mut pl: VkPipelineLayout = 0;
    if fn_create_pl(device, &pl_ci, ptr::null(), &mut pl) != VK_SUCCESS {
        fn_destroy_sm(device, vs, ptr::null());
        fn_destroy_sm(device, fs, ptr::null());
        return None;
    }

    let stages = [
        VkPipelineShaderStageCreateInfo {
            sType: 18, pNext: ptr::null(), flags: 0, stage: VK_SHADER_STAGE_VERTEX_BIT,
            module: vs, pName: b"main\0".as_ptr(), pSpecializationInfo: ptr::null(),
        },
        VkPipelineShaderStageCreateInfo {
            sType: 18, pNext: ptr::null(), flags: 0, stage: VK_SHADER_STAGE_FRAGMENT_BIT,
            module: fs, pName: b"main\0".as_ptr(), pSpecializationInfo: ptr::null(),
        },
    ];
    let binding = VkVertexInputBindingDescription {
        binding: 0,
        stride: std::mem::size_of::<GpuVertex>() as u32,
        inputRate: 0,
    };
    let attrs = [
        VkVertexInputAttributeDescription { location: 0, binding: 0, format: VK_FORMAT_R32G32B32A32_SFLOAT, offset: 0 },
        VkVertexInputAttributeDescription { location: 1, binding: 0, format: VK_FORMAT_R32G32B32A32_SFLOAT, offset: 16 },
    ];
    let vi = VkPipelineVertexInputStateCreateInfo {
        sType: 19, pNext: ptr::null(), flags: 0,
        vertexBindingDescriptionCount: 1, pVertexBindingDescriptions: &binding,
        vertexAttributeDescriptionCount: 2, pVertexAttributeDescriptions: attrs.as_ptr(),
    };
    let ia = VkPipelineInputAssemblyStateCreateInfo {
        sType: 20, pNext: ptr::null(), flags: 0, topology: 3, primitiveRestartEnable: 0,
    };
    let vp_state = VkPipelineViewportStateCreateInfo {
        sType: 22, pNext: ptr::null(), flags: 0,
        viewportCount: 1, pViewports: ptr::null(), scissorCount: 1, pScissors: ptr::null(),
    };
    let rs = VkPipelineRasterizationStateCreateInfo {
        sType: 23, pNext: ptr::null(), flags: 0,
        depthClampEnable: 0, rasterizerDiscardEnable: 0, polygonMode: 0,
        cullMode: 0, frontFace: 0, depthBiasEnable: 0,
        depthBiasConstantFactor: 0.0, depthBiasClamp: 0.0, depthBiasSlopeFactor: 0.0, lineWidth: 1.0,
    };
    let ms = VkPipelineMultisampleStateCreateInfo {
        sType: 24, pNext: ptr::null(), flags: 0, rasterizationSamples: 1,
        sampleShadingEnable: 0, minSampleShading: 0.0, pSampleMask: ptr::null(),
        alphaToCoverageEnable: 0, alphaToOneEnable: 0,
    };
    let sop = VkStencilOpState {
        failOp: 0, passOp: 0, depthFailOp: 0, compareOp: 0, compareMask: 0, writeMask: 0, reference: 0,
    };
    let ds = VkPipelineDepthStencilStateCreateInfo {
        sType: 25, pNext: ptr::null(), flags: 0,
        depthTestEnable: 1, depthWriteEnable: 1, depthCompareOp: 1, // LESS
        depthBoundsTestEnable: 0, stencilTestEnable: 0,
        front: sop, back: sop, minDepthBounds: 0.0, maxDepthBounds: 1.0,
    };
    let cb_att = VkPipelineColorBlendAttachmentState {
        blendEnable: 0,
        srcColorBlendFactor: 1, dstColorBlendFactor: 0, colorBlendOp: 0,
        srcAlphaBlendFactor: 1, dstAlphaBlendFactor: 0, alphaBlendOp: 0,
        colorWriteMask: 0xF,
    };
    let cb = VkPipelineColorBlendStateCreateInfo {
        sType: 26, pNext: ptr::null(), flags: 0, logicOpEnable: 0, logicOp: 0,
        attachmentCount: 1, pAttachments: &cb_att, blendConstants: [0.0; 4],
    };
    let dyn_states = [0i32, 1i32]; // VIEWPORT, SCISSOR
    let dyn_ci = VkPipelineDynamicStateCreateInfo {
        sType: 27, pNext: ptr::null(), flags: 0,
        dynamicStateCount: 2, pDynamicStates: dyn_states.as_ptr(),
    };
    let gp_ci = VkGraphicsPipelineCreateInfo {
        sType: 28, pNext: ptr::null(), flags: 0,
        stageCount: 2, pStages: stages.as_ptr(),
        pVertexInputState: &vi,
        pInputAssemblyState: &ia,
        pTessellationState: ptr::null(),
        pViewportState: &vp_state,
        pRasterizationState: &rs,
        pMultisampleState: &ms,
        pDepthStencilState: &ds,
        pColorBlendState: &cb,
        pDynamicState: &dyn_ci,
        layout: pl,
        renderPass: rp,
        subpass: 0,
        basePipelineHandle: 0,
        basePipelineIndex: -1,
    };
    let mut gp: VkPipeline = 0;
    let ok = fn_create_gp(device, 0, 1, &gp_ci, ptr::null(), &mut gp) == VK_SUCCESS;
    fn_destroy_sm(device, vs, ptr::null());
    fn_destroy_sm(device, fs, ptr::null());
    if ok {
        Some((rp, pl, gp))
    } else {
        None
    }
}

pub fn color_to_vec4(c: u32) -> [f32; 4] {
    [
        ((c >> 16) & 0xFF) as f32 / 255.0,
        ((c >> 8) & 0xFF) as f32 / 255.0,
        (c & 0xFF) as f32 / 255.0,
        ((c >> 24) & 0xFF) as f32 / 255.0,
    ]
}

pub const COLOR_ATTACHMENT_USAGE: VkFlags = 0x10;
pub const DEPTH_FORMAT: i32 = VK_FORMAT_D32_SFLOAT;
pub const DEPTH_USAGE: VkFlags = VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT;
pub const VBUF_USAGE: VkFlags = VK_BUFFER_USAGE_VERTEX_BUFFER_BIT;
pub const ASPECT_COLOR: VkFlags = VK_IMAGE_ASPECT_COLOR_BIT;
pub const ASPECT_DEPTH: VkFlags = VK_IMAGE_ASPECT_DEPTH_BIT;
