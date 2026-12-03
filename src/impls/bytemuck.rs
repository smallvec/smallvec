use {
    crate::SmallVec,
    alloc::alloc::Global,
    bytemuck::Zeroable
};

#[cfg_attr(docsrs, doc(cfg(feature = "bytemuck")))]
// SAFETY: the all-zero bit pattern is a valid empty, inline `SmallVec`.
// - `LocatedLength::new(0, false)` is `0`: length 0, not spilled.
// - `RawSmallVec`'s inline member is `MaybeUninit`, so any bytes are valid, and
//   the heap member is never read while inline.
// - `Global` is a zero-sized type in all three allocator backends.
// `Item: Zeroable` is not needed: no `Item` is read from zeroed storage.
unsafe impl<Item, const INLINE: usize> Zeroable for SmallVec<Item, INLINE, Global> {}
