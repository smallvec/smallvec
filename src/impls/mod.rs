#[cfg(feature = "arbitrary")]
mod arbitrary;
#[cfg(feature = "borsh")]
mod borsh;
#[cfg(feature = "bytemuck")]
mod bytemuck;
#[cfg(feature = "bytes")]
mod bytes;
mod comparisons;
mod conversions;
mod core;
#[cfg(feature = "defmt")]
mod defmt;
mod drop;
#[cfg(feature = "encase")]
mod encase;
mod fallback;
mod iter;
#[cfg(feature = "malloc-size-of")]
mod mallocsizeof;
#[cfg(feature = "proptest")]
mod proptest;
mod references;
#[cfg(feature = "rkyv")]
mod rkyv;
#[cfg(feature = "schemars")]
mod schemars;
#[cfg(feature = "serde")]
mod serde;
#[cfg(feature = "std")]
mod std;
#[cfg(feature = "zerocopy")]
mod zerocopy;
#[cfg(feature = "zeroize")]
mod zeroize;

pub(crate) use drop::DropDealloc;
