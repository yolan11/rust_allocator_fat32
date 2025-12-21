# FAT32 Core - Bibliothèque FAT32 no_std en Rust

Bibliothèque Rust no_std pour lire et manipuler des systèmes de fichiers FAT32.

## Fonctionnalités

- ✅ Parsing boot sector FAT32
- ✅ Navigation dans File Allocation Table
- ✅ Lecture répertoires et fichiers
- ✅ Support attributs fichiers

## Usage
```rust
use fat32::{Fat32Fs, io::DiskAccess};

// Implémenter trait DiskAccess pour votre backend I/O
let disk = /* votre implémentation */;

// Monter le volume
let mut fs = Fat32Fs::mount(disk)?;

// Lire répertoire racine
let entries = fs.read_root()?;
for entry in entries {
    println!("{} - {} octets", 
        entry.short_name(), 
        entry.file_size());
}
```

## Tests
```bash
# Tests unitaires
cargo test --lib

# Tous les tests
cargo test -- --include-ignored
```

## Contraintes

- **no_std** : Uniquement `core` et `alloc`
- Nécessite allocateur global (inclus `linked_list_allocator`)

## Licence

MIT
