# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Vulkan Object Hierarchy — Lifetime & Ownership Lattice 2026    ║
# ║ Explicit destruction • Strict parent-child topology • Zero-cost wrappers   ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── Level 0: Global singleton (process-wide) ───────────────────────────────
VkInstance
  └─ owns / parents ──► VkPhysicalDevice(s)


# ─── Level 1: Physical hardware abstraction ─────────────────────────────────
VkPhysicalDevice
  └─ spawns ──► VkDevice(s)                # logical devices


# ─── Level 2: Logical device (per-process GPU context) ──────────────────────
VkDevice
  ├─ owns ──► VkQueue(s)                   # graphics, compute, transfer, etc.
  ├─ owns ──► VkCommandPool(s)
  ├─ owns ──► VkDescriptorPool(s)
  ├─ owns ──► VkRenderPass(es)
  ├─ owns ──► VkPipelineCache / VkPipelineLayout(s)
  ├─ owns ──► VkSampler(s)
  ├─ owns ──► VkShaderModule(s)
  ├─ owns ──► VkFence(s) / VkSemaphore(s) / VkEvent(s)
  └─ parents (indirectly) ──► almost everything else


# ─── Level 3: Per-swapchain / per-frame resources ───────────────────────────
VkSwapchainKHR
  └─ produces ──► VkImage(s) [acquired, not owned]

VkImage / VkBuffer
  └─ bound to ──► VkDeviceMemory               # explicit bind
  └─ used in ──► VkImageView / VkBufferView


# ─── Level 4: View & attachment hierarchy ───────────────────────────────────
VkImageView
  └─ used in ──► VkFramebuffer(s)

VkFramebuffer
  └─ used in ──► VkRenderPass begin


# ─── Level 5: Execution & recording hierarchy ───────────────────────────────
VkCommandPool
  └─ allocates ──► VkCommandBuffer(s)

VkCommandBuffer
  ├─ records ──► VkRenderPass begin/end
  ├─ records ──► vkCmdBind* / vkCmdDraw* / vkCmdDispatch*
  └─ submitted to ──► VkQueue


# ─── Critical Ownership / Destruction Axioms ────────────────────────────────
#   1. Parent must outlive all children (explicit vkDestroy* calls).
#   2. No garbage collection — manual, strict RAII or scope-based destruction.
#   3. Almost everything is created from VkDevice (except Instance & Surface).
#   4. Swapchain images are the only major "produced but not owned" objects.
#   5. Correct destruction order prevents use-after-free & double-free bugs.

# Ash / vulkanalia style wrappers usually encode this hierarchy via lifetimes:
# 'a: Instance<'a> → PhysicalDevice<'a> → Device<'a> → Queue<'a>, etc.

Beep-bwoop. Zzzt-whirrr dweet-trill!
