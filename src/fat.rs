use alloc::vec::Vec;
use crate::{Result, Fat32Error};

#[cfg(test)]
use alloc::vec;

/// Représente un numéro de cluster dans un système de fichiers FAT32
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClusterNum(u32);

impl ClusterNum {

    /// Crée un nouveau numéro de cluster en masquant les bits inutiles
    pub fn new(val: u32) -> Self {
        Self(val & 0x0FFF_FFFF)
    }

    /// Obtient la valeur brute du numéro de cluster
    pub fn value(self) -> u32 {
        self.0
    }

    /// Cluster racine
    pub const ROOT: Self = Self(2);

    /// Vérifie si le cluster est valide
    pub fn is_valid(self) -> bool {
        self.0 >= 2 && self.0 < 0x0FFF_FFF8
    }

    /// Vérifie si le cluster est une fin de chaîne
    pub fn is_eoc(self) -> bool {
        self.0 >= 0x0FFF_FFF8
    }

    /// Vérifie si le cluster est libre
    pub fn is_free(self) -> bool {
        self.0 == 0
    }
}

/// Représente une table d'allocation de fichiers (FAT)
#[derive(Debug, Clone)]
pub struct FatTable {
    data: Vec<u8>,
}

impl FatTable {

    /// Crée une nouvelle table FAT à partir des données brutes
    pub fn new(data: Vec<u8>) -> Self {
        Self { data }
    }

    /// Lit une entrée de la table FAT pour un cluster donné
    pub fn read_entry(&self, cluster: ClusterNum) -> Result<ClusterNum> {
        let offset = (cluster.value() as usize) * 4;

        if offset + 4 > self.data.len() {
            return Err(Fat32Error::InvalidCluster(cluster.value()));
        }

        let val = u32::from_le_bytes([
            self.data[offset],
            self.data[offset + 1],
            self.data[offset + 2],
            self.data[offset + 3],
        ]);

        Ok(ClusterNum::new(val))
    }

    pub fn follow_chain(&self, start: ClusterNum) -> Result<Vec<ClusterNum>> {
        let mut chain = Vec::new();
        let mut current = start;
        const MAX_CHAIN: usize = 1_000_000;

        while current.is_valid() && chain.len() < MAX_CHAIN {
            chain.push(current);
            current = self.read_entry(current)?;

            if current.is_eoc() {
                break;
            }
        }

        if chain.len() >= MAX_CHAIN {
            return Err(Fat32Error::InvalidCluster(start.value()));
        }

        Ok(chain)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cluster_eoc() {
        assert!(ClusterNum::new(0x0FFF_FFF8).is_eoc());
        assert!(ClusterNum::new(0x0FFF_FFFF).is_eoc());
        assert!(!ClusterNum::new(5).is_eoc());
    }

    #[test]
    fn test_cluster_valid() {
        assert!(ClusterNum::new(2).is_valid());
        assert!(ClusterNum::new(100).is_valid());
        assert!(!ClusterNum::new(0).is_valid());
        assert!(!ClusterNum::new(1).is_valid());
        assert!(!ClusterNum::new(0x0FFF_FFFF).is_valid());
    }

    #[test]
    fn test_cluster_masking() {
        let c = ClusterNum::new(0xF000_0005);
        assert_eq!(c.value(), 0x0000_0005);
    }

    #[test]
    fn test_fat_read_entry() {
        let mut data = vec![0u8; 16];

        data[8..12].copy_from_slice(&3u32.to_le_bytes());

        let fat = FatTable::new(data);
        let next = fat.read_entry(ClusterNum::new(2)).unwrap();
        assert_eq!(next.value(), 3);
    }
}