use {
    crate::{
        SmallVec,
        locatedlength::LocatedLength,
        rawsmallvec::RawSmallVec
    },
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        fmt::{
            Debug,
            Formatter,
            Result as Formatted
        },
        hash::{
            Hash,
            Hasher
        }
    }
};

unsafe impl<Item: Send, const INLINE: usize, Heap: Allocator + Send> Send
    for SmallVec<Item, INLINE, Heap>
{
}

unsafe impl<Item: Sync, const INLINE: usize, Heap: Allocator + Sync> Sync
    for SmallVec<Item, INLINE, Heap>
{
}

impl<Item, const INLINE: usize> Default for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn default() -> Self { Self::new() }
}

impl<Item: Clone, const INLINE: usize, Heap: Allocator + Clone> Clone
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn clone(&self) -> SmallVec<Item, INLINE, Heap> {
        let mut vec = SmallVec {
            length: LocatedLength::new(0, false),
            raw: RawSmallVec::new(),
            allocator: self.allocator.clone()
        };

        vec.extend(self);

        vec
    }

    #[inline(always)]
    fn clone_from(&mut self, source: &Self) { self.clone_from_fallback(source); }
}

impl<Item: Hash, const INLINE: usize, Heap: Allocator> Hash for SmallVec<Item, INLINE, Heap> {
    fn hash<H: Hasher>(&self, state: &mut H) { self.as_ref().hash(state) }
}

impl<Item: Debug, const INLINE: usize, Heap: Allocator> Debug for SmallVec<Item, INLINE, Heap> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Formatted {
        f.debug_list().entries(self.iter()).finish()
    }
}
