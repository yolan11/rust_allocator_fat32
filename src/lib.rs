#![no_std]

extern crate alloc;

use linked_list_allocator::LockedHeap;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

// Modules
pub mod error;
pub mod boot;
pub mod fat;
pub mod dir;

// Ré-exports publics
pub use error::{Fat32Error, Result};