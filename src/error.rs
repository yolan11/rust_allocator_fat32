/// Erreurs possibles pour la librairie FAT32
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Fat32Error {
    /// Signature boot sector invalide
    InvalidBootSignature,
    /// Volume non FAT32
    NotFat32,
    /// Numéro de cluster invalide ou hors limites
    InvalidCluster(u32),
    /// Entrée de répertoire corrompue
    CorruptedEntry,
    /// Fin de chaine de clusters innatendue
    UnexpectedEoc,
    /// Erreur I/O générique
    IoError,
}

/// Résulstat type pour les opérations FAT32
pub type Result<T> = core::result::Result<T, Fat32Error>;