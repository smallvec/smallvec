use {
    crate::SmallVec,
    alloc::alloc::Global,
    core::{
        alloc::Allocator,
        mem::ManuallyDrop,
        ops::Range,
        ptr::slice_from_raw_parts_mut
    }
};

struct DropGuard<Item> {
    pointer: *mut Item,
    length: usize
}

impl<Item> Drop for DropGuard<Item> {
    #[inline]
    fn drop(&mut self) {
        unsafe {
            slice_from_raw_parts_mut(self.pointer, self.length).drop_in_place();
        }
    }
}

/// Fallback functions for various specialized methods. These are kept in
/// a separate implementation block for easy access whenever specialization is
/// disabled.
impl<Item, const INLINE: usize> SmallVec<Item, INLINE, Global> {
    /// Creates a `Smallvec` value where `elem` is repeated `n` times.
    /// This will use the inline storage, not the heap.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `n <= Self::inline_size()`.
    pub(crate) unsafe fn from_elem_fallback(elem: Item, n: usize) -> Self
    where Item: Clone {
        let mut result = Self::new();

        if n > 0 {
            let pointer = result.raw.as_mut_ptr_inline();
            let mut guard = DropGuard {
                pointer,
                length: 0
            };

            // SAFETY: The caller ensures that the first `n`
            // is smaller than the inline size.
            unsafe {
                for i in 0..(n - 1) {
                    pointer.add(i).write(elem.clone());
                    guard.length += 1;
                }
                _ = ManuallyDrop::new(guard);
                pointer.add(n - 1).write(elem);
            }
        }

        // SAFETY: The first `n` elements of the vector
        // have been initialized in the loop above.
        unsafe {
            result.set_len(n);
        }

        result
    }

    pub(crate) fn from_iter_fallback<I>(iter: I) -> Self
    where I: Iterator<Item = Item> {
        let (size, _) = iter.size_hint();
        let mut v = Self::with_capacity(size);
        v.extend_fallback(iter);
        v
    }

    /// Creates a `SmallVec` value based on the contents of `slice`.
    /// This will use the inline storage, not the heap.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `slice.len() <= Self::inline_size()`.
    pub(crate) unsafe fn from_slice_fallback(slice: &[Item]) -> Self
    where Item: Clone {
        let mut v = Self::new();

        let source = slice.as_ptr();
        let length = slice.len();
        let destination = v.as_mut_ptr();

        // SAFETY: The caller ensures that the slice length is smaller
        // than or equal to the inline length.
        unsafe {
            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..length {
                let val = (*source.add(i)).clone();
                destination.add(i).write(val);
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
        }

        // SAFETY: The elements were initialized in the loop above.
        unsafe {
            v.set_len(length);
        }

        v
    }
}

impl<Item, const INLINE: usize, Heap: Allocator> SmallVec<Item, INLINE, Heap> {
    pub(crate) fn extend_fallback<I>(&mut self, iter: I)
    where I: IntoIterator<Item = Item> {
        let mut iterator = iter.into_iter();
        while let Some(element) = iterator.next() {
            let length = self.len();
            if length == self.capacity() {
                let (lower, _) = iterator.size_hint();
                self.reserve(lower.saturating_add(1));
            }
            unsafe {
                self.as_mut_ptr().add(length).write(element);
                // Since next() executes user code which can panic we have to
                // bump the length after each step.
                // NB can't overflow since we would have had to alloc the
                // address space
                self.length.add(1);
            }
        }
    }

    /// Main worker for [`extend_from_within`].
    ///
    /// # Safety
    ///
    /// * The length of the vector is larger than or equal to `source.len()`.
    /// * The spare capacity of the vector is larger than or equal to
    ///   `source.len()`.
    ///
    /// [`extend_from_within`]: SmallVec::extend_from_within
    pub(crate) unsafe fn extend_from_within_fallback(&mut self, source: Range<usize>)
    where Item: Clone {
        let old_len = self.len();

        let start = source.start;
        let length = source.len();

        // SAFETY: The caller ensures that the vector has spare capacity
        // for at least `source.len()` elements. This implies that the loop
        // operates on valid memory.
        unsafe {
            let pointer = self.as_mut_ptr();
            let destination = pointer.add(old_len);
            let source = pointer.add(start);

            let mut guard = DropGuard {
                pointer: destination,
                length: 0
            };
            for i in 0..length {
                let val = (*source.add(i)).clone();
                destination.add(i).write(val);
                guard.length += 1;
            }
            _ = ManuallyDrop::new(guard);
        }

        // SAFETY: The elements were initialized in the loop above.
        unsafe {
            self.length.add(length);
        }
    }

    pub(crate) fn clone_from_fallback(&mut self, source: &[Item])
    where Item: Clone {
        // Inspired from `impl Clone for Vec`.

        // Drop anything that will not be overwritten.
        self.truncate(source.len());

        // SAFETY: self.length <= other.length due to the truncate above, so the
        // slices here are always in-bounds.
        let (init, tail) = unsafe { source.split_at_unchecked(self.len()) };

        // Reuse the contained values' allocations/resources.
        self.clone_from_slice(init);
        self.extend(tail.iter().cloned());
    }
}
