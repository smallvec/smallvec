#[cfg(feature = "nightly")]
use smallvec_macro::syntax;
use {
    crate::SmallVec,
    core::{
        alloc::{
            Allocator,
            Layout
        },
        ptr::{
            NonNull,
            slice_from_raw_parts_mut
        }
    }
};

pub(crate) struct DropDealloc<'valid, Heap: Allocator> {
    pub(crate) pointer: NonNull<u8>,
    pub(crate) size_bytes: usize,
    pub(crate) align: usize,
    pub(crate) allocator: &'valid Heap
}

impl<Heap: Allocator> Drop for DropDealloc<'_, Heap> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            if self.size_bytes > 0 {
                Allocator::deallocate(
                    self.allocator,
                    self.pointer,
                    Layout::from_size_align_unchecked(self.size_bytes, self.align)
                );
            }
        }
    }
}

#[cfg_attr(feature = "nightly", syntax(unsafe))]
impl<#[cfg_attr(feature = "nightly", may_dangle)] Item, const INLINE: usize, Heap: Allocator> Drop
    for SmallVec<Item, INLINE, Heap>
{
    #[inline]
    fn drop(&mut self) {
        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let pointer = unsafe { self.raw.as_mut_ptr(spilled) };
        // SAFETY: see above
        unsafe {
            let _drop_dealloc = if spilled {
                let capacity = self.raw.heap.len();
                Some(DropDealloc {
                    pointer: NonNull::new_unchecked(pointer as *mut u8),
                    size_bytes: capacity * size_of::<Item>(),
                    align: align_of::<Item>(),
                    allocator: &self.allocator
                })
            } else {
                None
            };
            slice_from_raw_parts_mut(pointer, length).drop_in_place();
        }
    }
}
