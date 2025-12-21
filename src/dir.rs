use bitflags::bitflags;
use alloc::string::String;
use crate::{Result, Fat32Error, fat::ClusterNum};

bitflags! {
    /// Attributs d'une entrée de répertoire FAT32
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct FileAttr: u8 {
        const READ_ONLY = 0x01;
        const HIDDEN    = 0x02;
        const SYSTEM    = 0x04;
        const VOLUME_ID = 0x08;
        const DIRECTORY = 0x10;
        const ARCHIVE   = 0x20;
        const LFN       = 0x0F;
    }
}

/// Entrée de répertoire FAT32 (32 octets)
#[derive(Debug, Clone)]
pub struct DirEntry {
    data: [u8; 32],
}

impl DirEntry {
    /// Parse une entrée de répertoire à partir de 32 octets
    pub fn parse(data: &[u8; 32]) -> Result<Self> {
        if data[0] == 0x00 {
            return Err(Fat32Error::CorruptedEntry);
        }
        if data[0] == 0xE5 {
            return Err(Fat32Error::CorruptedEntry);
        }
        Ok(Self { data: *data })
    }
    
    /// Nom court brut (11 octets)
    pub fn short_name_raw(&self) -> &[u8; 11] {
        self.data[0..11].try_into().unwrap()
    }
    
    /// Nom court formaté (avec point entre nom et extension)
    pub fn short_name(&self) -> String {
        let name = core::str::from_utf8(&self.data[0..8])
            .unwrap_or("????????")
            .trim_end();
        let ext = core::str::from_utf8(&self.data[8..11])
            .unwrap_or("???")
            .trim_end();
        
        if ext.is_empty() {
            String::from(name)
        } else {
            alloc::format!("{}.{}", name, ext)
        }
    }
    
    /// Attributs du fichier
    pub fn attributes(&self) -> FileAttr {
        FileAttr::from_bits_truncate(self.data[11])
    }
    
    /// Vérifie si c'est un répertoire
    pub fn is_directory(&self) -> bool {
        self.attributes().contains(FileAttr::DIRECTORY)
    }
    
    /// Vérifie si c'est une entrée LFN
    pub fn is_lfn(&self) -> bool {
        self.attributes() == FileAttr::LFN
    }
    
    /// Numéro du premier cluster (offset 20-21 et 26-27)
    pub fn first_cluster(&self) -> ClusterNum {
        let low = u16::from_le_bytes([self.data[26], self.data[27]]) as u32;
        let high = u16::from_le_bytes([self.data[20], self.data[21]]) as u32;
        ClusterNum::new((high << 16) | low)
    }
    
    /// Taille du fichier en octets (offset 28-31)
    pub fn file_size(&self) -> u32 {
        u32::from_le_bytes([
            self.data[28], self.data[29],
            self.data[30], self.data[31]
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_parse_end_of_dir() {
        let mut data = [0x20u8; 32];
        data[0] = 0x00;
        assert!(DirEntry::parse(&data).is_err());
    }
    
    #[test]
    fn test_parse_deleted() {
        let mut data = [0x20u8; 32];
        data[0] = 0xE5;
        assert!(DirEntry::parse(&data).is_err());
    }
    
    #[test]
    fn test_short_name() {
        let mut data = [0x20u8; 32];
        data[0..8].copy_from_slice(b"TEST    ");
        data[8..11].copy_from_slice(b"TXT");
        
        let entry = DirEntry::parse(&data).unwrap();
        assert_eq!(entry.short_name(), "TEST.TXT");
    }
    
    #[test]
    fn test_short_name_no_ext() {
        let mut data = [0x20u8; 32];
        data[0..8].copy_from_slice(b"TESTFILE");
        data[8..11].copy_from_slice(b"   ");
        
        let entry = DirEntry::parse(&data).unwrap();
        assert_eq!(entry.short_name(), "TESTFILE");
    }
    
    #[test]
    fn test_is_directory() {
        let mut data = [0x20u8; 32];
        data[0] = b'D';
        data[11] = FileAttr::DIRECTORY.bits();
        
        let entry = DirEntry::parse(&data).unwrap();
        assert!(entry.is_directory());
    }
    
    #[test]
    fn test_first_cluster() {
        let mut data = [0x20u8; 32];
        data[0] = b'F';
        data[26..28].copy_from_slice(&0x1234u16.to_le_bytes());
        data[20..22].copy_from_slice(&0x5678u16.to_le_bytes());
        
        let entry = DirEntry::parse(&data).unwrap();
        assert_eq!(entry.first_cluster().value(), 0x6781234);
    }
}