#![allow(dead_code)]

use std::fs::File;
use std::io::{Read, Write, Seek, SeekFrom};
use fat32::{Result, Fat32Error, io::DiskAccess};

pub struct FileDisk {
    file: File,
}

impl FileDisk {
    pub fn open(path: &str) -> std::io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;
        Ok(Self { file })
    }
}

impl DiskAccess for FileDisk {
    fn read_exact(&mut self, offset: u64, buf: &mut [u8]) -> Result<()> {
        self.file.seek(SeekFrom::Start(offset))
            .map_err(|_| Fat32Error::IoError)?;
        self.file.read_exact(buf)
            .map_err(|_| Fat32Error::IoError)?;
        Ok(())
    }
    
    fn write_exact(&mut self, offset: u64, buf: &[u8]) -> Result<()> {
        self.file.seek(SeekFrom::Start(offset))
            .map_err(|_| Fat32Error::IoError)?;
        self.file.write_all(buf)
            .map_err(|_| Fat32Error::IoError)?;
        Ok(())
    }
    
    fn sync(&mut self) -> Result<()> {
        self.file.sync_all()
            .map_err(|_| Fat32Error::IoError)?;
        Ok(())
    }
}