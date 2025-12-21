# Tests d'Intégration

## Créer une image de test
```bash
# Linux
dd if=/dev/zero of=tests/data/test.img bs=1M count=10
mkfs.fat -F 32 tests/data/test.img

# Ajouter fichiers de test
mkdir /tmp/fat32test
echo "Hello FAT32" > /tmp/fat32test/test.txt
mcopy -i tests/data/test.img /tmp/fat32test/test.txt ::
```

## Lancer les tests
```bash
# Tests unitaires uniquement
cargo test --lib

# Tous les tests (inclus intégration)
cargo test -- --include-ignored
```