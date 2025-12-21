use crate::Result;

/// Interface pour l'accès au disque
pub trait DiskAccess {
    /// Lit exactement `buf.len()` octets à partir de l'offset `offset` dans le disque
    fn read_exact(&mut self, offset: u64, buf: &mut [u8]) -> Result<()>;

    /// Écrit exactement `buf.len()` octets à l'offset `offset` dans le disque
    fn write_exact(&mut self, offset: u64, buf: &[u8]) -> Result<()>;

    /// Force l'écriture des buffers
    fn sync(&mut self) -> Result<()>;
}