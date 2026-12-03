#[cfg(feature = "std")]
extern crate std;

use {
    crate::SmallVec,
    alloc::alloc::Global,
    core::fmt::Debug,
    proptest::{
        arbitrary::Arbitrary as Proptest,
        collection::{
            SizeRange,
            VecStrategy,
            vec as create_vec
        },
        strategy::{
            Map as StrategyMap,
            Strategy
        }
    }
};

#[cfg_attr(docsrs, doc(cfg(feature = "proptest")))]
impl<Item, const INLINE: usize> Proptest for SmallVec<Item, INLINE, Global>
where Item: Proptest + Debug
{
    type Parameters = SizeRange;
    type Strategy = StrategyMap<VecStrategy<Item::Strategy>, fn(std::vec::Vec<Item>) -> Self>;

    #[inline]
    fn arbitrary_with(args: Self::Parameters) -> Self::Strategy {
        create_vec(Item::arbitrary(), args)
            .prop_map(|v: std::vec::Vec<Item>| SmallVec::from_iter(v))
    }
}
