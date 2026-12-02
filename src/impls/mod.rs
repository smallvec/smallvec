#[cfg(feature = "borsh")]
mod borsh;
#[cfg(feature = "malloc-size-of")]
mod mallocsizeof;
#[cfg(feature = "rkyv")]
mod rkyv;
#[cfg(feature = "serde")]
mod serde;
#[cfg(feature = "zerocopy")]
mod zerocopy;
