#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(not(feature = "std"), feature(alloc_error_handler))]

extern crate alloc;

#[cfg(feature = "std")]
extern crate std;

#[cfg(not(feature = "std"))]
use linked_list_allocator::LockedHeap;

#[cfg(not(feature = "std"))]
#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

#[cfg(not(feature = "std"))]
use core::alloc::Layout;

#[cfg(not(feature = "std"))]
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
pub mod slab_cache;
pub mod slab_allocator;


// Ré-exports publics
pub use error::{Fat32Error, Result};
pub use fs::Fat32Fs;