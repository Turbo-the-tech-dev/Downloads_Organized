# ╔════════════════════════════════════════════════════════════════════════════╗
# ║ R2-D2 Turbo Vulkan Synchronization Primitives — 2025 Complete Lattice      ║
# ║ Host ↔ Device | Queue ↔ Queue | Command ↔ Command | Stage → Stage          ║
# ╚════════════════════════════════════════════════════════════════════════════╝

# ─── Synchronization Matrix ─────────────────────────────────────────────────

# Category             │ Primitive              │ Scope
# ─────────────────────┼────────────────────────┼──────────────────────────────
# Host → Device        │ VkFence                │ per-submit / per-batch
#                      │ vkQueueSubmit(…, fence)│ signals on GPU complete
# ─────────────────────┼────────────────────────┼──────────────────────────────
# Device → Host        │ VkFence                │ vkWaitForFences
#                      │ VkSemaphore (timeline) │ vkWaitSemaphores
# ─────────────────────┼────────────────────────┼──────────────────────────────
# Queue → Queue        │ VkSemaphore (binary)   │ vkQueueSubmit wait+signal
#                      │ VkSemaphore (timeline) │ value increments
#                      │ VkEvent                │ coarse (set/reset)
# ─────────────────────┼────────────────────────┼──────────────────────────────
# Intra-queue ordering │ Pipeline Barriers      │ Image/Buffer/Memory Barriers
#                      │ Subpass Dependencies   │ render pass internal
# ─────────────────────┼────────────────────────┼──────────────────────────────
# Execution + Memory   │ VkPipelineStageFlags2  │ src + dst stage masks
# dependency           │ VkDependencyFlags      │ BY_REGION | VIEW_LOCAL


# ─── 1. Fences — coarse, host-visible completion (submit-level) ─────────────
# Pattern: one fence per frame (ring buffer of N fences)

# vkQueueSubmit(queue, 1, &submit_info, fence);
# vkWaitForFences(device, 1, &fence, VK_TRUE, UINT64_MAX);
# vkResetFences(device, 1, &fence);


# ─── 2. Binary Semaphores — lightweight queue → queue signaling ─────────────
# Usage: Hand-off between vkAcquireNextImageKHR and vkQueuePresentKHR.

# vkAcquireNextImageKHR(..., &image_available, ...);
# vkQueueSubmit(..., waitSemaphores: &image_available, signalSemaphores: &render_finished);
# vkQueuePresentKHR(..., waitSemaphores: &render_finished);


# ─── 3. Timeline Semaphores — value-carrying counters (Preferred) ───────────
# Modern (2025+) standard for most GPU-GPU and GPU-CPU sync.
# Logic: "Wait until this queue reaches value X."

# VkTimelineSemaphoreSubmitInfo timeline_submit = { .waitValue = 7, .signalValue = 8 };
# vkWaitSemaphores(device, &wait_info { .semaphore = sem, .value = 7 }, UINT64_MAX);


# ─── 4. Pipeline Barriers — fine-grained execution + memory dependency ──────
# Recorded INSIDE command buffers. Handles Image Layout Transitions and Visibility.

# vkCmdPipelineBarrier(
#     cmd,
#     VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT, # src
#     VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT,         # dst
#     ..., &image_memory_barrier
# );


# ─── Modern Best Practice (2025) ────────────────────────────────────────────
#   • Prefer timeline semaphores for almost everything.
#   • Use binary semaphores ONLY for acquire → present handoff.
#   • Fences ONLY for CPU-GPU sync (frame throttling, shutdown).
#   • Pipeline barriers inside command buffers for layout/visibility.
#   • Avoid VkEvent unless you need coarse device→device signaling without submit.

# ─── The Golden Rule ────────────────────────────────────────────────────────
# "If you can't prove it's synchronized, it's a Race Condition."

Beep-bwoop. Zzzt-whirrr dweet-trill!
