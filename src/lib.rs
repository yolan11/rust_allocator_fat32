#![no_std]

#[cfg(not(test))]
extern crate alloc;

#[cfg(not(test))]
use linked_list_allocator::LockedHeap;

#[cfg(not(test))]
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

// Modules
pub mod error;
pub mod boot;
pub mod fat;
pub mod dir;

// Ré-exports publics
pub use error::{Fat32Error, Result};