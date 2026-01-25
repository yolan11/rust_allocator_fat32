/// Module pour la gestion d'un allocateur.
use core::alloc::Layout;
use core::ptr;
use crate::slab_cache::SlabCache;

/// Tailles de chaque slab.
const SLAB_SIZES: [usize; 4] = [16, 64, 256, 1024];

/// Tailles de mémoire pour chaque cache de slab.
const CACHE_MEMORY_SIZES: [usize; 4] = [4096, 4096, 4096, 4096];

/// Allocateur de slabs.
pub struct SlabAllocator {
    // Les 4 caches de tailles fixes.
    caches: [SlabCache; 4],
}

impl SlabAllocator {

    /// Crée un nouvel allocateur de slabs avec la mémoire fournie.
    pub fn new(memory: *mut u8, memory_size: usize) -> Self {
        // Vérifier qu'on a assez de mémoire
        let total_needed: usize = CACHE_MEMORY_SIZES.iter().sum();
        assert!(
            memory_size >= total_needed,
            "Not enough memory: need at least {} bytes, got {}",
            total_needed,
            memory_size
        );
        
        let mut caches_array: [core::mem::MaybeUninit<SlabCache>; 4] =
            unsafe { core::mem::MaybeUninit::uninit().assume_init() };
        
        // Initialiser chaque cache
        let mut offset = 0;
        

        for i in 0..4 {
            let cache_start = unsafe { memory.add(offset) };
            let cache_size = CACHE_MEMORY_SIZES[i];

            caches_array[i] = core::mem::MaybeUninit::new(
                SlabCache::new(SLAB_SIZES[i], cache_start, cache_size)
            );

            offset += cache_size;
        }

        // Convertir MaybeUninit en types initialisés
        let caches = unsafe {
            core::mem::transmute::<_, [SlabCache; 4]>(caches_array)
        };

        Self { caches }
    }

    /// Alloue un bloc de mémoire selon le layout demandé.
    pub fn alloc(&mut self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        let align = layout.align();

        // Cas spécial : allocation de taille 0
        if size == 0 {
            // Retourner un pointeur non-null mais dangling
            return layout.align() as *mut u8;
        }

        // Chercher le cache approprié
        for cache in &mut self.caches {
            // Vérifier que le cache peut satisfaire la demande
            if cache.block_size() >= size && cache.block_size() >= align {
                // Essayer d'allouer
                if let Some(ptr) = cache.alloc() {
                    return ptr;
                }
                // Si ce cache est plein, continuer vers le suivant
            }
        }

        // Aucun cache ne peut satisfaire la demande
        ptr::null_mut()
    }

    /// Libère un bloc précédemment alloué
    pub unsafe fn dealloc(&mut self, ptr: *mut u8, layout: Layout) {
        // Pointeur null ou allocation de taille 0
        if ptr.is_null() || layout.size() == 0 {
            return;
        }

        // Trouver le cache correspondant
        for cache in &mut self.caches {
            if cache.contains(ptr) {
                cache.dealloc(ptr);
                return;
            }
        }

        // Si on arrive ici, le pointeur ne correspond à aucun cache
        #[cfg(debug_assertions)]
        panic!("Attempted to deallocate pointer that doesn't belong to this allocator");
    }

    /// Statistiques de l'allocateur.
    pub fn stats(&self) -> AllocatorStats {
        let mut stats = AllocatorStats {
            total_capacity_bytes: 0,
            total_allocated_bytes: 0,
            total_available_bytes: 0,
            cache_stats: [CacheStats::default(); 4],
        };

        for (i, cache) in self.caches.iter().enumerate() {
            let block_size = cache.block_size();
            let capacity = cache.capacity();
            let used = cache.used();
            let available = cache.available();

            stats.cache_stats[i] = CacheStats {
                block_size,
                total_blocks: capacity,
                used_blocks: used,
                available_blocks: available,
            };

            stats.total_capacity_bytes += capacity * block_size;
            stats.total_allocated_bytes += used * block_size;
            stats.total_available_bytes += available * block_size;
        }

        stats
    }

    /// Retourne le nombre de caches dans l'allocateur.
    pub fn cache_count(&self) -> usize {
        self.caches.len()
    }

    /// Retourne une référence au cache à l'index donné.
    pub fn cache_at(&self, index: usize) -> &SlabCache {
        &self.caches[index]
    }
}

/// Statistiques d'un cache individuel.
#[derive(Debug, Clone, Copy, Default)]
pub struct CacheStats {
    // Taille de chaque bloc
    pub block_size: usize,
    // Nombre total de blocs
    pub total_blocks: usize,
    // Nombre de blocs utilisés
    pub used_blocks: usize,
    // Nombre de blocs disponibles
    pub available_blocks: usize,
}

/// Statistiques globales de l'allocateur.
#[derive(Debug, Clone, Copy)]
pub struct AllocatorStats {
    // Bytes totaux de capacité
    pub total_capacity_bytes: usize,
    // Bytes alloués
    pub total_allocated_bytes: usize,
    // Bytes disponibles
    pub total_available_bytes: usize,
    // Statistiques par cache
    pub cache_stats: [CacheStats; 4],
}

/// Affichage formaté des statistiques de l'allocateur.
impl core::fmt::Display for AllocatorStats {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "Slab Allocator Statistics:")?;
        writeln!(f, "  Total capacity:  {} bytes", self.total_capacity_bytes)?;
        writeln!(f, "  Allocated:       {} bytes", self.total_allocated_bytes)?;
        writeln!(f, "  Available:       {} bytes", self.total_available_bytes)?;
        writeln!(f, "  Utilization:     {:.1}%", 
            (self.total_allocated_bytes as f64 / self.total_capacity_bytes as f64) * 100.0)?;
        writeln!(f, "\nPer-cache breakdown:")?;
        
        for (i, cache_stat) in self.cache_stats.iter().enumerate() {
            writeln!(f, "  Cache {} ({} bytes):", i, cache_stat.block_size)?;
            writeln!(f, "    Blocks: {}/{} used", 
                cache_stat.used_blocks, cache_stat.total_blocks)?;
            writeln!(f, "    Utilization: {:.1}%",
                (cache_stat.used_blocks as f64 / cache_stat.total_blocks as f64) * 100.0)?;
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_allocator_creation() {
        let mut backing = [0u8; 16384];
        let allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        assert_eq!(allocator.cache_count(), 4);
        
        // Vérifier les tailles des caches
        assert_eq!(allocator.cache_at(0).block_size(), 16);
        assert_eq!(allocator.cache_at(1).block_size(), 64);
        assert_eq!(allocator.cache_at(2).block_size(), 256);
        assert_eq!(allocator.cache_at(3).block_size(), 1024);
    }

    #[test]
    fn test_small_allocation() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        // Allouer 12 bytes → devrait aller dans le cache 16B
        let layout = Layout::from_size_align(12, 8).unwrap();
        let ptr = allocator.alloc(layout);

        assert!(!ptr.is_null());
        
        // Vérifier que le cache 16B a été utilisé
        assert_eq!(allocator.cache_at(0).used(), 1);
        assert_eq!(allocator.cache_at(1).used(), 0);
    }

    #[test]
    fn test_medium_allocation() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        // Allouer 50 bytes → devrait aller dans le cache 64B
        let layout = Layout::from_size_align(50, 8).unwrap();
        let ptr = allocator.alloc(layout);

        assert!(!ptr.is_null());
        
        // Vérifier que le cache 64B a été utilisé
        assert_eq!(allocator.cache_at(0).used(), 0);
        assert_eq!(allocator.cache_at(1).used(), 1);
    }

    #[test]
    fn test_large_allocation() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        // Allouer 800 bytes → devrait aller dans le cache 1024B
        let layout = Layout::from_size_align(800, 8).unwrap();
        let ptr = allocator.alloc(layout);

        assert!(!ptr.is_null());
        assert_eq!(allocator.cache_at(3).used(), 1);
    }

    #[test]
    fn test_too_large_allocation() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        // Allouer 2000 bytes → devrait échouer (> 1024)
        let layout = Layout::from_size_align(2000, 8).unwrap();
        let ptr = allocator.alloc(layout);

        assert!(ptr.is_null());
    }

    #[test]
    fn test_alignment() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        // Allouer 10 bytes aligné sur 16 → devrait aller dans cache 16B ou plus
        let layout = Layout::from_size_align(10, 16).unwrap();
        let ptr = allocator.alloc(layout);

        assert!(!ptr.is_null());
        // Vérifier l'alignement
        assert_eq!(ptr as usize % 16, 0);
    }

    #[test]
    fn test_alloc_dealloc() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        let layout = Layout::from_size_align(50, 8).unwrap();
        let ptr = allocator.alloc(layout);
        assert!(!ptr.is_null());
        assert_eq!(allocator.cache_at(1).used(), 1);

        unsafe {
            allocator.dealloc(ptr, layout);
        }
        assert_eq!(allocator.cache_at(1).used(), 0);
    }

    #[test]
    fn test_multiple_allocations() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        let layout = Layout::from_size_align(50, 8).unwrap();
        
        let ptr1 = allocator.alloc(layout);
        let ptr2 = allocator.alloc(layout);
        let ptr3 = allocator.alloc(layout);

        assert!(!ptr1.is_null());
        assert!(!ptr2.is_null());
        assert!(!ptr3.is_null());
        
        // Vérifier que les pointeurs sont différents
        assert_ne!(ptr1, ptr2);
        assert_ne!(ptr2, ptr3);
        
        assert_eq!(allocator.cache_at(1).used(), 3);
    }

    #[test]
    fn test_zero_size_allocation() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        let layout = Layout::from_size_align(0, 1).unwrap();
        let ptr = allocator.alloc(layout);

        // Doit retourner un pointeur non-null mais dangling
        assert!(!ptr.is_null());
        
        // Aucun cache ne devrait être utilisé
        for i in 0..4 {
            assert_eq!(allocator.cache_at(i).used(), 0);
        }
    }

    #[test]
    fn test_stats() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        let stats_before = allocator.stats();
        assert_eq!(stats_before.total_allocated_bytes, 0);

        // Allouer quelque chose
        let layout = Layout::from_size_align(50, 8).unwrap();
        let _ptr = allocator.alloc(layout);

        let stats_after = allocator.stats();
        assert_eq!(stats_after.total_allocated_bytes, 64); // 1 bloc de 64B
        assert!(stats_after.total_available_bytes < stats_before.total_available_bytes);
    }

    #[test]
    fn test_fallback_to_larger_cache() {
        let mut backing = [0u8; 16384];
        let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

        let layout = Layout::from_size_align(12, 8).unwrap();

        // Remplir le cache 16B
        let capacity = allocator.cache_at(0).capacity();
        for _ in 0..capacity {
            let ptr = allocator.alloc(layout);
            assert!(!ptr.is_null());
        }

        // Le cache 16B est plein
        assert!(allocator.cache_at(0).is_full());

        // La prochaine allocation devrait aller dans le cache 64B
        let ptr_overflow = allocator.alloc(layout);
        assert!(!ptr_overflow.is_null());
        assert_eq!(allocator.cache_at(1).used(), 1);
    }
}
