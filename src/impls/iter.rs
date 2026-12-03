use {
    crate::SmallVec,
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        slice::{
            Iter,
            IterMut
        }
    }
};

impl<Item, const INLINE: usize, Heap: Allocator> Extend<Item> for SmallVec<Item, INLINE, Heap> {
    #[inline(always)]
    fn extend<I: IntoIterator<Item = Item>>(&mut self, iter: I) { self.extend_fallback(iter); }
}

impl<'valid, Item: Clone + 'valid, const INLINE: usize, Heap: Allocator> Extend<&'valid Item>
    for SmallVec<Item, INLINE, Heap>
{
    #[inline(always)]
    fn extend<I: IntoIterator<Item = &'valid Item>>(&mut self, iter: I) {
        self.extend_fallback(iter.into_iter().cloned());
    }
}

impl<Item, const INLINE: usize> FromIterator<Item> for SmallVec<Item, INLINE, Global> {
    #[inline(always)]
    fn from_iter<I: IntoIterator<Item = Item>>(iter: I) -> Self {
        Self::from_iter_fallback(iter.into_iter())
    }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid SmallVec<Item, INLINE, Heap>
{
    type IntoIter = Iter<'valid, Item>;
    type Item = &'valid Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl<'valid, Item, const INLINE: usize, Heap: Allocator> IntoIterator
    for &'valid mut SmallVec<Item, INLINE, Heap>
{
    type IntoIter = IterMut<'valid, Item>;
    type Item = &'valid mut Item;

    #[inline(always)]
    fn into_iter(self) -> Self::IntoIter { self.iter_mut() }
}
