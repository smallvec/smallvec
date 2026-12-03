use {
    crate::SmallVec,
    core::alloc::Allocator,
    defmt::{
        Format,
        Formatter as DeFormatter,
        write as dewrite
    }
};

impl<Item: Format, const INLINE: usize, Heap: Allocator> Format for SmallVec<Item, INLINE, Heap> {
    fn format(&self, fmt: DeFormatter<'_>) {
        dewrite!(fmt, "{=[?]}", self.as_ref());
    }
}
