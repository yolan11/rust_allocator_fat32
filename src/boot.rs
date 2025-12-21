use crate::{Result, Fat32Error};


#[derive(Debug, Clone)]
pub struct BootSector {
    data: [u8; 512],
}

impl BootSector {
    /// Parse un boot sector à partir d'un tableau de 512 octets
    pub fn parse(data: [u8; 512]) -> Result<Self> {
        // Vérifie la signature du boot sector
        if data[510] != 0x55 || data[511] != 0xAA {
            return Err(Fat32Error::InvalidBootSignature);
        }

        // Vérifie que le volume est bien FAT32
        let sectors_per_fat16 = u16::from_le_bytes([data[22], data[23]]);
        if sectors_per_fat16 != 0 {
            return Err(Fat32Error::NotFat32);
        }

        Ok(Self { data: data })    
    }

    /// Octets par secteur
    pub fn bytes_per_sector(&self) -> u16 {
        u16::from_le_bytes([self.data[11], self.data[12]])
    }

    /// Secteurs par cluster
    pub fn sectors_per_cluster(&self) -> u8 {
        self.data[13]
    }

    /// Secteurs réservés avant la première FAT
    pub fn reserved_sectors(&self) -> u16 {
        u16::from_le_bytes([self.data[14], self.data[15]])
    }

    /// Nombre de FATs
    pub fn num_fats(&self) -> u8 {
        self.data[16]
    }

    /// Secteurs par FAT pour FAT32
    pub fn sectors_per_fat(&self) -> u32 {
        u32::from_le_bytes([
            self.data[36],
            self.data[37],
            self.data[38],
            self.data[39],
        ])
    }

    /// Cluster du repertoire racine
    pub fn root_cluster(&self) -> u32 {
        u32::from_le_bytes([
            self.data[44],
            self.data[45],
            self.data[46],
            self.data[47],
        ])
    }

    /// Taille d'un cluster en octets
    pub fn cluster_size(&self) -> u32 {
        u32::from(self.sectors_per_cluster()) * u32::from(self.bytes_per_sector())
    }

    /// Offset de la première FAT en octets
    pub fn fat_offset(&self) -> u64 {
        u64::from(self.reserved_sectors()) * u64::from(self.bytes_per_sector())
    }

    /// Offset de la zone de données en octets
    pub fn data_offset(&self) -> u64 {
        let fat_size = u64::from(self.sectors_per_fat()) * u64::from(self.bytes_per_sector());
        self.fat_offset() + (u64::from(self.num_fats()) * fat_size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_invalid_signature(){
        let data = [0u8; 512];
        assert_eq!(
            BootSector::parse(data).unwrap_err(),
            Fat32Error::InvalidBootSignature
        );
    }

    #[test]
    fn test_valid_signature(){
        let mut data = [0u8; 512];
        data[510] = 0x55;
        data[511] = 0xAA;
        // sectors_per_fat16 = 0 (FAT32)
        data[22] = 0; 
        data[23] = 0; 

        let boot_sector = BootSector::parse(data).unwrap();
        assert_eq!(boot_sector.bytes_per_sector(), 0);
    }

    #[test]
    fn test_not_fat32(){
        let mut data = [0u8; 512];
        data[510] = 0x55;
        data[511] = 0xAA;
        // sectors_per_fat16 != 0 (not FAT32)
        data[22] = 1; 
        data[23] = 0;

        assert_eq!(
            BootSector::parse(data).unwrap_err(),
            Fat32Error::NotFat32
        );
    }
    
    #[test]
    fn test_cluster_size_calculation(){
        let mut data = [0u8; 512];
        data[510] = 0x55;
        data[511] = 0xAA;
        // bytes_per_sector = 512
        data[11] = 0x00; 
        data[12] = 0x02; 
        // sectors_per_cluster = 4
        data[13] = 4; 

        let boot = BootSector::parse(data).unwrap();
        assert_eq!(boot.cluster_size(), 512 * 4);
    }
}