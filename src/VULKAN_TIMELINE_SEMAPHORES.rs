// Vulkan Timeline Semaphores — Production Patterns 2025
// Modern, preferred synchronization primitive (VK_KHR_timeline_semaphore)
// ──────────────────────────────────────────────────────────────────────────────

use ash::vk;
use std::sync::{Arc, Mutex};
use std::thread;

// ──────────────────────────────────────────────────────────────────────────────
// 1. Basic single-queue producer → consumer with timeline value progression

pub struct TimelineContext {
    pub device: ash::Device,
    pub timeline_sem: vk::Semaphore,
}

impl TimelineContext {
    pub fn new(device: ash::Device) -> Self {
        let mut type_info = vk::SemaphoreTypeCreateInfo {
            s_type: vk::StructureType::SEMAPHORE_TYPE_CREATE_INFO,
            semaphore_type: vk::SemaphoreType::TIMELINE,
            initial_value: 0,
            ..Default::default()
        };

        let create_info = vk::SemaphoreCreateInfo {
            s_type: vk::StructureType::SEMAPHORE_CREATE_INFO,
            p_next: &type_info as *const _ as *const _,
            ..Default::default()
        };

        let timeline_sem = unsafe { device.create_semaphore(&create_info, None) }.unwrap();

        Self { device, timeline_sem }
    }

    pub fn submit_producer(&self, cmd_buf: vk::CommandBuffer, queue: vk::Queue, value: u64) {
        let timeline_submit = vk::TimelineSemaphoreSubmitInfo {
            s_type: vk::StructureType::TIMELINE_SEMAPHORE_SUBMIT_INFO,
            wait_semaphore_value_count: 0,
            p_wait_semaphore_values: std::ptr::null(),
            signal_semaphore_value_count: 1,
            p_signal_semaphore_values: &value,
            ..Default::default()
        };

        let submit_info = vk::SubmitInfo {
            s_type: vk::StructureType::SUBMIT_INFO,
            p_next: &timeline_submit as *const _ as *const _,
            command_buffer_count: 1,
            p_command_buffers: &cmd_buf,
            ..Default::default()
        };

        unsafe {
            self.device.queue_submit(queue, &[submit_info], vk::Fence::null()).unwrap();
        }
    }

    pub fn wait_for_value(&self, value: u64, timeout_ns: u64) -> vk::Result {
        let wait_info = vk::SemaphoreWaitInfo {
            s_type: vk::StructureType::SEMAPHORE_WAIT_INFO,
            flags: vk::SemaphoreWaitFlags::empty(),
            semaphore_count: 1,
            p_semaphores: &self.timeline_sem,
            p_values: &value,
            ..Default::default()
        };

        unsafe { self.device.wait_semaphores(&wait_info, timeout_ns) }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 2. Multi-frame ring-buffer pattern (most common in real engines)

pub const MAX_FRAMES_IN_FLIGHT: usize = 3;

pub struct FrameSync {
    pub device: ash::Device,
    pub timeline_sem: vk::Semaphore,
    pub frame_values: [u64; MAX_FRAMES_IN_FLIGHT],
    pub current_frame: usize,
}

impl FrameSync {
    pub fn begin_frame(&mut self) -> u64 {
        let wait_value = self.frame_values[self.current_frame];
        
        let wait_info = vk::SemaphoreWaitInfo {
            s_type: vk::StructureType::SEMAPHORE_WAIT_INFO,
            semaphore_count: 1,
            p_semaphores: &self.timeline_sem,
            p_values: &wait_value,
            ..Default::default()
        };

        unsafe { self.device.wait_semaphores(&wait_info, u64::MAX).unwrap() };

        let signal_value = wait_value + 1;
        self.frame_values[self.current_frame] = signal_value;
        signal_value
    }

    pub fn submit_frame(&self, queue: vk::Queue, cmd_buf: vk::CommandBuffer, signal_value: u64) {
        let timeline_info = vk::TimelineSemaphoreSubmitInfo {
            signal_semaphore_value_count: 1,
            p_signal_semaphore_values: &signal_value,
            ..Default::default()
        };

        let submit = vk::SubmitInfo {
            p_next: &timeline_info as *const _ as *const _,
            command_buffer_count: 1,
            p_command_buffers: &cmd_buf,
            ..Default::default()
        };

        unsafe { self.device.queue_submit(queue, &[submit], vk::Fence::null()).unwrap(); }
    }

    pub fn advance(&mut self) {
        self.current_frame = (self.current_frame + 1) % MAX_FRAMES_IN_FLIGHT;
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 3. Cross-queue timeline semaphore usage (graphics → compute → transfer)

pub struct MultiQueueSync {
    pub device: ash::Device,
    pub timeline_sem: vk::Semaphore,
    pub gfx_queue: vk::Queue,
    pub compute_queue: vk::Queue,
}

impl MultiQueueSync {
    pub fn chain_workloads(&self, gfx_cmd: vk::CommandBuffer, comp_cmd: vk::CommandBuffer) {
        // Compute waits for ≥ 10, then signals 20
        let wait_values  = [10u64];
        let signal_values = [20u64];

        let timeline_info = vk::TimelineSemaphoreSubmitInfo {
            wait_semaphore_value_count: 1,
            p_wait_semaphore_values: wait_values.as_ptr(),
            signal_semaphore_count: 1,
            p_signal_semaphore_values: signal_values.as_ptr(),
            ..Default::default()
        };

        let submit = vk::SubmitInfo {
            p_next: &timeline_info as *const _ as *const _,
            command_buffer_count: 1,
            p_command_buffers: &comp_cmd,
            ..Default::default()
        };

        unsafe { self.device.queue_submit(self.compute_queue, &[submit], vk::Fence::null()).unwrap(); }
    }
}

// ──────────────────────────────────────────────────────────────────────────────
// 4. Host polling / async waiter thread example

pub fn spawn_semaphore_poller(device: ash::Device, sem: vk::Semaphore, target_value: u64) {
    std::thread::spawn(move || {
        let wait_info = vk::SemaphoreWaitInfo {
            semaphore_count: 1,
            p_semaphores: &sem,
            p_values: &target_value,
            ..Default::default()
        };

        unsafe {
            let res = device.wait_semaphores(&wait_info, u64::MAX);
            if res == vk::Result::SUCCESS {
                println!("GPU reached timeline value {}", target_value);
            }
        }
    });
}
