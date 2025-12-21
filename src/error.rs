/// Erreur de base pour la librairie FAT32.
#[derive(Debug)]
pub enum Fat32Error {
    /// Fonctionnalité non implémentée.
    NotImplemented,
}

/// Résulstat type pour les opérations FAT32.
pub type Result<T> = core::result::Result<T, Fat32Error>;