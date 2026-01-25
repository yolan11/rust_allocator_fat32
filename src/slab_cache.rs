///! Module pour la gestion d'un cache de slab en Rust.
use core::ptr;

/// Structure représentant un cache de slab pour la gestion efficace de la mémoire.
pub struct SlabCache {
    // taille de chaque bloc en bytes
    block_size: usize,

    // pointeur vers le début de la liste libre
    free_list: Option<*mut u8>,

    // nombre total de blocs dans le cache
    total_blocks: usize,

    // nombre de blocs actuellement utilisés
    used_blocks: usize,

    // pointeur vers le debut de la mémoire allouée pour le cache
    #[allow(dead_code)]
    backing_memory: *mut u8,

    // taille totale de la mémoire allouée pour le cache
    memory_size: usize,
}

#[inline]
fn align_up(addr: usize, align: usize) -> usize {
    debug_assert!(align.is_power_of_two());
    (addr + align - 1) & !(align - 1)
}

impl SlabCache {
    /// Initialise une nouvelle instance de SlabCache.
    pub fn new(block_size: usize, memory: *mut u8, memory_size: usize) -> Self {
        // Vérifie que la taille du bloc est suffisante pour stocker un pointeur.
        assert!(
            block_size >= core::mem::size_of::<*mut u8>(),
            "Block_size ({}) must be at least {} bytes to store a pointer",
            block_size,
            core::mem::size_of::<*mut u8>()
        );

        // Aligne le pointeur de mémoire de base
        let align = block_size.max(core::mem::align_of::<usize>());
        let base = memory as usize;
        let aligned = align_up(base, align);
        let padding = aligned - base;

        let usable_size = memory_size.saturating_sub(padding);

        // Calcule le nombre total de blocs pouvant être alloués.
        let total_blocks = usable_size / block_size;

        // Pointeur vers le début de la mémoire alignée.
        let start_ptr = aligned as *mut u8;

        let free_list = if total_blocks > 0 {
            unsafe { Self::initialize_free_list(start_ptr, block_size, total_blocks) }
        } else {
            None
        };

        Self {
            block_size,
            free_list,
            total_blocks,
            used_blocks: 0,
            backing_memory: memory,
            memory_size,
        }
    }

    /// Initialise la liste libre en chaînant les blocs de mémoire.
    unsafe fn initialize_free_list(
        memory: *mut u8,
        block_size: usize,
        total_blocks: usize,
    ) -> Option<*mut u8> {
        if total_blocks == 0 {
            return None;
        }

        // Chaîne les blocs de mémoire.
        for i in 0..total_blocks {
            // Calcule l'adresse du bloc courant.
            let current_block = memory.add(i * block_size);

            // Calcule l'adresse du bloc suivant ou null si c'est le dernier bloc.
            let next_block = if i + 1 < total_blocks {
                memory.add((i +1) * block_size)
            } else {
                ptr::null_mut()
            };

            // Stocke le pointeur vers le bloc suivant dans le bloc courant.
            let current_as_ptr = current_block as *mut *mut u8;
            *current_as_ptr = next_block;
        }

        // Retourne le pointeur vers le premier bloc.
        Some(memory)
    }

    /// retourne la taille d'un bloc dans le cache
    pub fn block_size(&self) -> usize {
        self.block_size
    }

    /// retourne la capacité totale du cache en nombre de blocs
    pub fn capacity(&self) -> usize {
        self.total_blocks
    }

    /// retourne le nombre de blocs actuellement utilisés
    pub fn used(&self) -> usize {
        self.used_blocks
    }

    /// retourne le nombre de blocs disponibles
    pub fn available(&self) -> usize {
        self.total_blocks - self.used_blocks
    }

    /// retourne vrai si le cache est plein
    pub fn is_full(&self) -> bool {
        self.used_blocks == self.total_blocks
    }

    /// retourne vrai si le cache est vide
    pub fn is_empty(&self) -> bool {
        self.used_blocks == 0
    }

    /// Alloue un bloc de mémoire à partir du cache.
    pub fn alloc(&mut self) -> Option<*mut u8> {
        // Vérifie s'il y a des blocs libres disponibles.
        if let Some(free_block) = self.free_list {
            unsafe {
                // Caster le bloc en *const mut u8 pour accéder au pointeur.
                let next_ptr = *(free_block as *const *mut u8);

                // Met à jour la liste libre pour pointer vers le bloc suivant.
                self.free_list = if next_ptr.is_null() {
                    None
                } else {
                    Some(next_ptr)
                };

                // Incrémente le compteur de blocs utilisés.
                self.used_blocks += 1;

                // Retourne le bloc alloué.
                Some(free_block)
            }
        } else {

            // Aucun bloc libre disponible.
            None
        }
    }

    /// Désalloue un bloc de mémoire et le retourne au cache.
    pub unsafe fn dealloc(&mut self, ptr: *mut u8) {
        // Vérifie qu'il y a des blocs utilisés avant de désallouer.
        debug_assert!(
            self.used_blocks > 0,
            "Attempting to deallocate from an empty SlabCache"
        );

        // Caster le bloc en *mut *mut u8 pour pouvoir écrire le pointeur.
        let ptr_as_next = ptr as *mut *mut u8;

        // stocker l'ancien head de la free list dans le bloc désalloué
        *ptr_as_next = self.free_list.unwrap_or(core::ptr::null_mut());

        // ce bloc devient le nouveau head
        self.free_list = Some(ptr);

        // décrémenter le compteur
        self.used_blocks -= 1;
    }

    /// Vérifie si un pointeur donné appartient à la mémoire gérée par ce cache.
    #[allow(dead_code)]
    pub fn contains(&self, ptr: *mut u8) -> bool {
        let start = self.backing_memory as usize;
        let end = start + self.memory_size;
        let addr = ptr as usize;
        addr >= start && addr < end
    }
}

/// Implémentation du trait Debug pour SlabCache
impl core::fmt::Debug for SlabCache {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("SlabCache")
            .field("block_size", &self.block_size)
            .field("total_blocks", &self.total_blocks)
            .field("used_blocks", &self.used_blocks)
            .field("available", &self.available())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(align(1024))]
    struct Aligned<const N: usize>([u8; N]);

    #[test]
    fn test_cache_creation() {
        let mut backing = Aligned::<1024>([0u8; 1024]);
        let cache = SlabCache::new(64, backing.0.as_mut_ptr(), 1024);

        assert_eq!(cache.block_size(), 64);
        assert_eq!(cache.capacity(), 16);
        assert_eq!(cache.used(), 0);
        assert_eq!(cache.available(), 16);
        assert!(cache.is_empty());
        assert!(!cache.is_full());
    }

    #[test]
    fn test_cache_with_small_blocks() {
        let mut backing = Aligned::<128>([0u8; 128]);
        let cache = SlabCache::new(16, backing.0.as_mut_ptr(), 128);

        assert_eq!(cache.capacity(), 8);
    }

    #[test]
    #[should_panic(expected = "must be at least")]
    fn test_cache_too_small_block_size() {
        let mut backing = Aligned::<128>([0u8; 128]);
        let _cache = SlabCache::new(4, backing.0.as_mut_ptr(), 128);
    }

    #[test]
    fn test_free_list_initialization() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        assert!(cache.free_list.is_some());
    }

    #[test]
    fn test_single_allocation(){
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr = cache.alloc();
        assert!(ptr.is_some());
        assert_eq!(cache.used(), 1);
        assert_eq!(cache.available(), 3);
        assert!(!cache.is_empty());
    }

    #[test]
    fn test_multiple_allocations() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr1 = cache.alloc().expect("Allocation 1 failed");
        let ptr2 = cache.alloc().expect("Allocation 2 failed");
        let ptr3 = cache.alloc().expect("Allocation 3 failed");
        let ptr4 = cache.alloc().expect("Allocation 4 failed");

        assert_eq!(cache.used(), 4);
        assert_eq!(cache.available(), 0);
        assert!(cache.is_full());

        assert_ne!(ptr1, ptr2);
        assert_ne!(ptr2, ptr3);
        assert_ne!(ptr3, ptr4);
    }

    #[test]
    fn test_allocation_when_full() {
        let mut backing = Aligned::<128>([0u8; 128]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 128);

        cache.alloc().expect("Allocation 1 failed");
        cache.alloc().expect("Allocation 2 failed");

        let ptr = cache.alloc();
        assert!(ptr.is_none());
        assert!(cache.is_full());
    }

    #[test]
    fn test_deallocation() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr = cache.alloc().expect("Allocation failed");
        assert_eq!(cache.used(), 1);

        unsafe {
            cache.dealloc(ptr);
        }

        assert_eq!(cache.used(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn test_alloc_dealloc_alloc() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr1 = cache.alloc().expect("First allocation failed");
        assert_eq!(cache.used(), 1);

        unsafe {
            cache.dealloc(ptr1);
        }
        assert_eq!(cache.used(), 0);

        let ptr2 = cache.alloc().expect("Second allocation failed");
        assert_eq!(cache.used(), 1);

        assert_eq!(ptr1, ptr2, "Reallocated pointer should be the same as the first one");
    }

    #[test]
    fn test_multiple_dealloc() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr1 = cache.alloc().expect("Allocation 1 failed");
        let ptr2 = cache.alloc().expect("Allocation 2 failed");
        let ptr3 = cache.alloc().expect("Allocation 3 failed");
        assert_eq!(cache.used(), 3);

        unsafe {
            cache.dealloc(ptr2);
            cache.dealloc(ptr1);
            cache.dealloc(ptr3);
        }

        assert_eq!(cache.used(), 0);
        assert!(cache.is_empty());
    }

    #[test]
    fn test_contains() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        let ptr = cache.alloc().expect("Allocation failed");
        assert!(cache.contains(ptr));

        let outside = &mut 0u8 as *mut u8;
        assert!(!cache.contains(outside));
    }

    #[test]
    #[should_panic(expected = "empty SlabCache")]
    fn test_dealloc_on_empty_cache_panics() {
        let mut backing = Aligned::<256>([0u8; 256]);
        let mut cache = SlabCache::new(64, backing.0.as_mut_ptr(), 256);

        unsafe {
            cache.dealloc(backing.0.as_mut_ptr());
        }
    }
}
