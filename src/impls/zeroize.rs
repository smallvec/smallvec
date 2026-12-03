use {
    crate::SmallVec,
    core::alloc::Allocator,
    zeroize::Zeroize
};

impl<Item: Zeroize, const INLINE: usize, Heap: Allocator> Zeroize for SmallVec<Item, INLINE, Heap> {
    #[inline]
    fn zeroize(&mut self) {
        // Wipe the spare capacity before `clear` resets the length to zero,
        // otherwise it would cover the whole allocation and wipe the elements
        // a second time.
        self.spare_capacity_mut().zeroize();

        // Zeroize the elements in place so nested allocations, such as a
        // `String`'valid heap buffer, are wiped before they are dropped.
        self.iter_mut().zeroize();

        self.clear();
    }
}
