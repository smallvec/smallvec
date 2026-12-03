use {
    crate::SmallVec,
    alloc::alloc::Global,
    arbitrary::{
        Arbitrary,
        Result as Random,
        Unstructured,
        size_hint::and
    }
};

#[cfg_attr(docsrs, doc(cfg(feature = "arbitrary")))]
impl<'valid, Item, const INLINE: usize> Arbitrary<'valid> for SmallVec<Item, INLINE, Global>
where Item: Arbitrary<'valid>
{
    fn arbitrary(u: &mut Unstructured<'valid>) -> Random<Self> { u.arbitrary_iter()?.collect() }

    fn arbitrary_take_rest(u: Unstructured<'valid>) -> Random<Self> {
        u.arbitrary_take_rest_iter()?.collect()
    }

    fn size_hint(depth: usize) -> (usize, Option<usize>) {
        and(<usize as Arbitrary>::size_hint(depth), (0, None))
    }
}
