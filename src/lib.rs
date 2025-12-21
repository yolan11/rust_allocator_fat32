#![no_std]
#![feature(alloc_error_handler)]

extern crate alloc;

#[cfg(not(test))]
use linked_list_allocator::LockedHeap;

#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

#[cfg(not(test))]
use core::alloc::Layout;

#[cfg(not(test))]
#[alloc_error_handler]
fn alloc_error(_layout: Layout) -> ! {
    loop {}
}

// Modules
pub mod error;
pub mod boot;
pub mod fat;
pub mod dir;
pub mod io;
pub mod fs;


// Ré-exports publics
pub use error::{Fat32Error, Result};
pub use fs::Fat32Fs;