# rust_allocator_fat32

Projet Rust `no_std` réalisé dans un cadre académique, composé de deux parties :

- CC1 : Implémentation d’un système de fichiers FAT32
- CC2 : Implémentation d’un Slab Allocator

Le projet est conçu pour fonctionner sans la bibliothèque standard (`no_std`) et repose uniquement sur `core` et `alloc`.

## CC1 – FAT32 Core

Bibliothèque Rust no_std permettant de lire et manipuler un système de fichiers FAT32.

### Fonctionnalités

- Parsing du boot sector FAT32
- Navigation dans la File Allocation Table
- Lecture des répertoires et fichiers
- Support des attributs de fichiers

## Quick Start

```rust
use fat32::{Fat32Fs, io::DiskAccess};

// Implémenter le trait DiskAccess pour votre backend I/O
let disk = /* votre implémentation */;

// Monter le volume FAT32
let mut fs = Fat32Fs::mount(disk)?;

// Lire le répertoire racine
let entries = fs.read_root()?;
for entry in entries {
    println!("{} - {} octets",
        entry.short_name(),
        entry.file_size());
}
``` 

## Tests

cargo test


## CC2 - Slab Allocator

Documentation complète du projet Slab Allocator (CC2).

## Vue d'ensemble

Ce projet implémente un slab allocator en `no_std` pour systèmes embarqués. Il gère la mémoire via des caches de tailles fixes pour des allocations/désallocations ultra-rapides (O(1)).

## Objectifs du CC2

- Comprendre la théorie des slab allocators
- Implémenter `SlabCache` (un cache de taille fixe)
- Implémenter `SlabAllocator` (gestionnaire multi-caches)
- Écrire des tests exhaustifs
- Documenter avec Rustdoc

## Architecture


SlabAllocator (16 KB total)
├── Cache 16B   : 4 KB → 256 blocs
├── Cache 64B   : 4 KB → 64 blocs
├── Cache 256B  : 4 KB → 16 blocs
└── Cache 1024B : 4 KB → 4 blocs


## Quick Start

```rust
use rust_allocator_fat32::slab_allocator::SlabAllocator;
use core::alloc::Layout;

let mut backing = [0u8; 16384];
let mut allocator = SlabAllocator::new(backing.as_mut_ptr(), 16384);

let layout = Layout::from_size_align(50, 8).unwrap();
let ptr = allocator.alloc(layout);

if !ptr.is_null() {
    unsafe { allocator.dealloc(ptr, layout); }
}
```

## 🧪 Tests

cargo test


### Résultats attendus
```
running 40 tests
test slab_cache::tests::test_cache_creation ... ok
test slab_cache::tests::test_single_allocation ... ok
test slab_allocator::tests::test_allocator_creation ... ok
test slab_integration_tests::test_mixed_allocation_sizes ... ok
...

test result: ok. 40 passed; 0 failed
```


## Documentation détaillée

Voir [`docs/cc2_theory.md`](docs/cc2_theory.md) pour la théorie complète.

## Checklist de rendu

- [x] Théorie (docs/cc2_theory.md)
- [x] SlabCache implémenté
- [x] SlabAllocator implémenté
- [x] 40 tests (unitaires + intégration)
- [x] Rustdoc complète
- [x] README
- [x] Rapport final

## 🔗 Repository

https://github.com/yolan11/rust_allocator_fat32
Branche : `cc2-slab-allocator`