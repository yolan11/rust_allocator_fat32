#![allow(dead_code)]

use fat32::slab_allocator::SlabAllocator;
use core::alloc::Layout;

/// Allocation simple
pub fn example_basic_allocation() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(50, 8).unwrap();
    let ptr = allocator.alloc(layout);

    if !ptr.is_null() {
        unsafe { allocator.dealloc(ptr, layout); }
    }
}

/// Gestion d'un buffer circulaire
pub fn example_circular_buffers() {
    const BUFFER_SIZE: usize = 256;
    const NUM_BUFFERS: usize = 10;

    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(BUFFER_SIZE, 8).unwrap();
    let mut buffers: [*mut u8; NUM_BUFFERS] = [core::ptr::null_mut(); NUM_BUFFERS];

    for i in 0..NUM_BUFFERS {
        buffers[i] = allocator.alloc(layout);
    }

    for ptr in &buffers {
        if !ptr.is_null() {
            unsafe { allocator.dealloc(*ptr, layout); }
        }
    }
}

/// Statistiques d'allocation
pub fn example_statistics() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(100, 8).unwrap();
    let _ptr1 = allocator.alloc(layout);
    let _ptr2 = allocator.alloc(layout);

    let stats = allocator.stats();
    
    let _ = stats.total_allocated_bytes;
    let _ = stats.total_capacity_bytes;
}

/// Gestion des erreurs d'allocation
#[cfg(feature = "std")]
pub fn example_error_handling() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(1000, 8).unwrap();

    let mut ptrs = Vec::new();
    loop {
        let ptr = allocator.alloc(layout);
        if ptr.is_null() {
            break;
        }
        ptrs.push(ptr);
    }

    for ptr in ptrs {
        unsafe { allocator.dealloc(ptr, layout); }
    }
}

/// Allocation typée
pub fn example_typed_allocation() {
    #[repr(C)]
    struct Node {
        value: i32,
        next: Option<*mut Node>,
    }

    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::new::<Node>();
    let ptr = allocator.alloc(layout) as *mut Node;

    if !ptr.is_null() {
        unsafe {
            (*ptr).value = 42;
            (*ptr).next = None;

            allocator.dealloc(ptr as *mut u8, layout);
        }
    }
}

fn main() {}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples_run() {
        example_basic_allocation();
        example_circular_buffers();
        example_statistics();
        example_typed_allocation();
    }
}