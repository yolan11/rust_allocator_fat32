mod common;

use common::FileDisk;
use fat32::Fat32Fs;

#[test]
#[ignore] // Ignorer si pas d'image de test
fn test_mount_real_image() {
    // Créer d'abord une image avec:
    // dd if=/dev/zero of=tests/data/test.img bs=1M count=10
    // mkfs.fat -F 32 tests/data/test.img
    
    let disk = FileDisk::open("tests/data/test.img")
        .expect("Image de test manquante");
    
    let fs = Fat32Fs::mount(disk)
        .expect("Échec montage");
    
    assert_eq!(fs.boot().bytes_per_sector(), 512);
}

#[test]
#[ignore]
fn test_read_root() {
    let disk = FileDisk::open("tests/data/test.img")
        .expect("Image de test manquante");
    
    let mut fs = Fat32Fs::mount(disk)
        .expect("Échec montage");
    
    let entries = fs.read_root()
        .expect("Échec lecture racine");
    
    // Image vierge devrait avoir au moins volume label
    println!("Fichiers trouvés: {}", entries.len());
    for entry in &entries {
        println!("  - {}", entry.short_name());
    }
}