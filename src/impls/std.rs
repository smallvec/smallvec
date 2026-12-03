extern crate std;
use {
    crate::SmallVec,
    core::alloc::Allocator,
    std::io::{
        Result as IoResult,
        Write
    }
};

#[cfg_attr(docsrs, doc(cfg(feature = "std")))]
impl<const INLINE: usize, Heap: Allocator> Write for SmallVec<u8, INLINE, Heap> {
    #[inline]
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        self.extend(buf);
        Ok(buf.len())
    }

    #[inline]
    fn write_all(&mut self, buf: &[u8]) -> IoResult<()> {
        self.extend(buf);
        Ok(())
    }

    #[inline(always)]
    fn flush(&mut self) -> IoResult<()> { Ok(()) }
}
