use alloc::vec::Vec;
use crate::{
    Result, Fat32Error,
    boot::BootSector,
    fat::{FatTable, ClusterNum},
    dir::DirEntry,
    io::DiskAccess,
};

/// Système de fichiers FAT32
pub struct Fat32Fs<D: DiskAccess> {
    disk: D,
    boot: BootSector,
    fat: FatTable,
}

impl<D: DiskAccess> Fat32Fs<D> {
   
    /// Monte le système de fichiers à partir d'un accès disque
    pub fn mount(mut disk: D) -> Result<Self> {
        // Lire boot sector (512 premiers octets)
        let mut boot_data = [0u8; 512];
        disk.read_exact(0, &mut boot_data)?;
        let boot = BootSector::parse(boot_data)?;
        
        // Lire la première FAT
        let fat_size = boot.sectors_per_fat() as usize 
                       * boot.bytes_per_sector() as usize;
        let mut fat_data = alloc::vec![0u8; fat_size];
        disk.read_exact(boot.fat_offset(), &mut fat_data)?;
        let fat = FatTable::new(fat_data);
        
        Ok(Self { disk, boot, fat })
    }
    
    /// Accède au boot sector
    pub fn boot(&self) -> &BootSector {
        &self.boot
    }
    
    /// Lit le répertoire racine
    pub fn read_root(&mut self) -> Result<Vec<DirEntry>> {
        let root_cluster = ClusterNum::new(self.boot.root_cluster());
        self.read_directory(root_cluster)
    }
    
    /// Lit le contenu d'un répertoire racine à partir d'un cluster de départ
    fn read_directory(&mut self, start: ClusterNum) -> Result<Vec<DirEntry>> {
        let clusters = self.fat.follow_chain(start)?;
        let mut entries = Vec::new();
        
        for cluster in clusters {
            let data = self.read_cluster(cluster)?;
            
            // Parser toutes les entrées de 32 octets
            for chunk in data.chunks_exact(32) {
                if chunk[0] == 0x00 {
                    return Ok(entries);
                }
                if chunk[0] == 0xE5 {
                    continue;
                }
                
                let entry_data: [u8; 32] = chunk.try_into().unwrap();
                if let Ok(entry) = DirEntry::parse(&entry_data) {
                    if !entry.is_lfn() {
                        entries.push(entry);
                    }
                }
            }
        }
        
        Ok(entries)
    }
    
    /// Lit les données d'un cluster donné
    fn read_cluster(&mut self, cluster: ClusterNum) -> Result<Vec<u8>> {
        if !cluster.is_valid() {
            return Err(Fat32Error::InvalidCluster(cluster.value()));
        }
        
        let offset = self.cluster_to_offset(cluster);
        let size = self.boot.cluster_size() as usize;
        let mut data = alloc::vec![0u8; size];
        self.disk.read_exact(offset, &mut data)?;
        Ok(data)
    }
    
    /// Convertit un numéro de cluster en offset disque
    fn cluster_to_offset(&self, cluster: ClusterNum) -> u64 {
        let data_start = self.boot.data_offset();
        let cluster_size = self.boot.cluster_size() as u64;
        data_start + ((cluster.value() as u64 - 2) * cluster_size)
    }
}