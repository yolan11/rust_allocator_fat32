use fat32::slab_allocator::SlabAllocator;
use core::alloc::Layout;

/// Scénario d'allocations mixtes 
#[test]
fn test_mixed_allocation_sizes() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // Allouer des tailles variées
    let small = Layout::from_size_align(8, 8).unwrap();
    let medium = Layout::from_size_align(100, 8).unwrap();
    let large = Layout::from_size_align(500, 8).unwrap();

    let ptr_small = allocator.alloc(small);
    let ptr_medium = allocator.alloc(medium);
    let ptr_large = allocator.alloc(large);

    assert!(!ptr_small.is_null());
    assert!(!ptr_medium.is_null());
    assert!(!ptr_large.is_null());

    // Vérifier les stats
    let stats = allocator.stats();
    assert!(stats.total_allocated_bytes > 0);

    // Libérer
    unsafe {
        allocator.dealloc(ptr_small, small);
        allocator.dealloc(ptr_medium, medium);
        allocator.dealloc(ptr_large, large);
    }

    // Vérifier que tout est libéré
    let stats_after = allocator.stats();
    assert_eq!(stats_after.total_allocated_bytes, 0);
}

/// Simulation d'une file de messages
#[test]
fn test_message_queue_simulation() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // Structure d'un message (64 bytes max)
    let msg_layout = Layout::from_size_align(48, 8).unwrap();

    // Allouer 10 messages
    let mut messages: [*mut u8; 10] = [core::ptr::null_mut(); 10];
    for i in 0..10 {
        messages[i] = allocator.alloc(msg_layout);
        assert!(!messages[i].is_null());
    }

    // Vérifier qu'on a utilisé le cache 64B
    assert_eq!(allocator.cache_at(1).used(), 10);

    // Traiter les messages (libérer au fur et à mesure)
    for i in 0..10 {
        unsafe {
            allocator.dealloc(messages[i], msg_layout);
        }
    }

    // Tous les messages sont libérés
    assert_eq!(allocator.cache_at(1).used(), 0);
}

/// Stress test - allouer/libérer en boucle
#[test]
fn test_allocation_stress() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(32, 8).unwrap();

    // 100 cycles d'allocation/libération
    for _ in 0..100 {
        let ptr = allocator.alloc(layout);
        assert!(!ptr.is_null());
        
        unsafe {
            allocator.dealloc(ptr, layout);
        }
    }

    // Vérifier que tout est libéré
    let stats = allocator.stats();
    assert_eq!(stats.total_allocated_bytes, 0);
}

/// Fragmentation interne 
#[test]
fn test_internal_fragmentation() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // Allouer un très petit bloc (1 byte)
    let tiny_layout = Layout::from_size_align(1, 1).unwrap();
    let ptr = allocator.alloc(tiny_layout);
    assert!(!ptr.is_null());

    let stats = allocator.stats();
    
    // Devrait utiliser le cache 16B
    assert_eq!(stats.total_allocated_bytes, 16);
    
    // Gaspillage = 15 bytes
    let waste = stats.total_allocated_bytes - tiny_layout.size();
    assert_eq!(waste, 15);

    unsafe {
        allocator.dealloc(ptr, tiny_layout);
    }
}

/// Saturation d'un cache spécifique
#[test]
fn test_cache_saturation() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(1000, 8).unwrap();
    
    // Le cache 1024B a une capacité de 4 blocs dans notre configuration
    let capacity = allocator.cache_at(3).capacity();
    assert_eq!(capacity, 3);

    let mut ptrs: [*mut u8; 3] = [core::ptr::null_mut(); 3];

    // Remplir complètement le cache
    for i in 0..3 {
        ptrs[i] = allocator.alloc(layout);
        assert!(!ptrs[i].is_null());
    }

    // Le cache doit être plein
    assert!(allocator.cache_at(3).is_full());

    // La prochaine allocation doit échouer
    let overflow = allocator.alloc(layout);
    assert!(overflow.is_null());

    // Libérer un bloc
    unsafe {
        allocator.dealloc(ptrs[0], layout);
    }

    // Maintenant on peut allouer à nouveau
    let new_ptr = allocator.alloc(layout);
    assert!(!new_ptr.is_null());
}

/// Alignement strict
#[test]
fn test_strict_alignment() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // Tester différents alignements
    let alignments = [1, 2, 4, 8, 16, 32, 64];

    for &align in &alignments {
        let layout = Layout::from_size_align(10, align).unwrap();
        let ptr = allocator.alloc(layout);
        
        if !ptr.is_null() {
            // Vérifier que le pointeur est correctement aligné
            assert_eq!(
                ptr as usize % align,
                0,
                "Pointer not aligned to {} bytes",
                align
            );

            unsafe {
                allocator.dealloc(ptr, layout);
            }
        }
    }
}

/// Réutilisation des blocs 
#[test]
fn test_lifo_reuse() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(50, 8).unwrap();

    // Allouer 3 blocs
    let ptr1 = allocator.alloc(layout);
    let ptr2 = allocator.alloc(layout);
    let ptr3 = allocator.alloc(layout);

    // Libérer dans l'ordre : ptr2, ptr1, ptr3
    unsafe {
        allocator.dealloc(ptr2, layout);
        allocator.dealloc(ptr1, layout);
        allocator.dealloc(ptr3, layout);
    }

    // Réallouer 3 blocs et vérifier l'ordre LIFO
    let realloc1 = allocator.alloc(layout);
    assert_eq!(realloc1, ptr3);

    let realloc2 = allocator.alloc(layout);
    assert_eq!(realloc2, ptr1);

    let realloc3 = allocator.alloc(layout);
    assert_eq!(realloc3, ptr2);
}

/// Statistiques détaillées
#[test]
fn test_detailed_statistics() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // État initial
    let initial_stats = allocator.stats();
    assert_eq!(initial_stats.total_allocated_bytes, 0);
    assert_eq!(initial_stats.total_capacity_bytes, 15024);

    // Allouer dans différents caches
    let small_layout = Layout::from_size_align(10, 8).unwrap();
    let medium_layout = Layout::from_size_align(50, 8).unwrap();
    let large_layout = Layout::from_size_align(300, 8).unwrap();

    let ptr_small = allocator.alloc(small_layout);
    let ptr_medium = allocator.alloc(medium_layout);
    let ptr_large = allocator.alloc(large_layout);

    let stats = allocator.stats();
    
    // Cache 16B : 1 bloc utilisé
    assert_eq!(stats.cache_stats[0].used_blocks, 1);
    
    // Cache 64B : 1 bloc utilisé
    assert_eq!(stats.cache_stats[1].used_blocks, 1);
    
    // Cache 1024B : 1 bloc utilisé
    assert_eq!(stats.cache_stats[3].used_blocks, 1);

    // Total alloué = 16 + 64 + 1024 = 1104 bytes
    assert_eq!(stats.total_allocated_bytes, 16 + 64 + 1024);

    // Nettoyer
    unsafe {
        allocator.dealloc(ptr_small, small_layout);
        allocator.dealloc(ptr_medium, medium_layout);
        allocator.dealloc(ptr_large, large_layout);
    }
}

/// omportement avec allocation taille 0
#[test]
fn test_zero_size_behavior() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let zero_layout = Layout::from_size_align(0, 1).unwrap();
    let ptr = allocator.alloc(zero_layout);

    // Doit retourner un pointeur non-null mais dangling
    assert!(!ptr.is_null());

    // Aucun cache ne doit être affecté
    for i in 0..4 {
        assert_eq!(allocator.cache_at(i).used(), 0);
    }

    // Dealloc ne doit rien faire
    unsafe {
        allocator.dealloc(ptr, zero_layout);
    }
}

/// Multiples allocations puis libération en bloc
#[test]
fn test_batch_deallocation() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(30, 8).unwrap();
    const COUNT: usize = 50;
    let mut ptrs: [*mut u8; COUNT] = [core::ptr::null_mut(); COUNT];

    // Allouer 50 blocs
    for i in 0..COUNT {
        ptrs[i] = allocator.alloc(layout);
        assert!(!ptrs[i].is_null());
    }

    let stats_before = allocator.stats();
    assert!(stats_before.total_allocated_bytes > 0);

    // Libérer tous les blocs
    for ptr in &ptrs {
        unsafe {
            allocator.dealloc(*ptr, layout);
        }
    }

    let stats_after = allocator.stats();
    assert_eq!(stats_after.total_allocated_bytes, 0);
}

/// Test de performance basique
#[test]
fn test_allocation_performance_smoke() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(64, 8).unwrap();
    const ITERATIONS: usize = 1000;

    // Allouer et libérer immédiatement (pire cas pour le cache)
    for _ in 0..ITERATIONS {
        let ptr = allocator.alloc(layout);
        if ptr.is_null() {
            panic!("Allocation failed during performance test");
        }
        unsafe {
            allocator.dealloc(ptr, layout);
        }
    }

}

/// Vérification de la non-corruption mémoire
#[test]
fn test_memory_integrity() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    let layout = Layout::from_size_align(64, 8).unwrap();

    // Allouer un bloc et écrire dedans
    let ptr = allocator.alloc(layout);
    assert!(!ptr.is_null());

    unsafe {
        // Écrire un pattern dans le bloc
        let slice = core::slice::from_raw_parts_mut(ptr, 64);
        for (i, byte) in slice.iter_mut().enumerate() {
            *byte = (i % 256) as u8;
        }

        // Vérifier qu'on peut relire les données
        for (i, byte) in slice.iter().enumerate() {
            assert_eq!(*byte, (i % 256) as u8);
        }

        allocator.dealloc(ptr, layout);
    }
}

/// Test d'alignement égal à la taille du bloc
#[test]
fn test_alignment_equals_block_size() {
    let mut backing = [0u8; 16384];
    let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

    // Allouer 8 bytes aligné sur 64 bytes
    let layout = Layout::from_size_align(8, 64).unwrap();
    let ptr = allocator.alloc(layout);

    assert!(!ptr.is_null());
    assert_eq!(ptr as usize % 64, 0); // Vérifier l'alignement

    // Vérifier que le cache 64B a un bloc utilisé
    assert_eq!(allocator.cache_at(1).used(), 1);

    unsafe {
        allocator.dealloc(ptr, layout);
    }
}