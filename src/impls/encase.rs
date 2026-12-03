use {
    crate::SmallVec,
    core::alloc::Allocator,
    encase::impl_rts_array
};

// The encase macro requires the element type parameter to be named `T`.
impl_rts_array!(
    SmallVec<T, INLINE, Heap>;
    (T, const INLINE: usize, Heap: Allocator);
    using len truncate
);
