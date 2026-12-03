use {
    crate::SmallVec,
    bytes::{
        Buf,
        BufMut,
        buf::UninitSlice
    },
    core::alloc::Allocator
};

unsafe impl<const INLINE: usize, Heap: Allocator> BufMut for SmallVec<u8, INLINE, Heap> {
    #[inline(always)]
    fn remaining_mut(&self) -> usize {
        // A vector can never have more than isize::MAX bytes
        isize::MAX as usize - self.len()
    }

    #[inline]
    unsafe fn advance_mut(&mut self, cnt: usize) {
        let length = self.len();
        let remaining = self.capacity() - length;

        if remaining < cnt {
            panic!("advance out of bounds: the length is {remaining} but advancing by {cnt}");
        }

        // Addition will not overflow since the sum is at most the capacity.
        unsafe { self.length.add(cnt) };
    }

    #[inline]
    fn chunk_mut(&mut self) -> &mut UninitSlice {
        if self.capacity() == self.len() {
            self.reserve(64); // Grow the smallvec
        }

        let (length, spilled) = self.length.parts();
        // SAFETY: the tag tells which member is active
        let capacity = unsafe { self.raw.capacity(spilled) };
        let pointer = unsafe { self.raw.as_mut_ptr(spilled) };
        // SAFETY: Since `pointer` is valid for `capacity` bytes,
        // `pointer.add(length)` must be valid for `capacity - length` bytes.
        // The subtraction will not underflow since `length <= capacity`.
        unsafe { UninitSlice::from_raw_parts_mut(pointer.add(length), capacity - length) }
    }

    // Specialize these methods so they can skip checking `remaining_mut`
    // and `advance_mut`.
    #[inline]
    fn put<Item: Buf>(&mut self, mut source: Item)
    where Self: Sized {
        // In case the source isn't contiguous, reserve upfront.
        self.reserve(source.remaining());

        while source.has_remaining() {
            let s = source.chunk();
            let l = s.len();
            self.extend(s);
            source.advance(l);
        }
    }

    #[inline(always)]
    fn put_slice(&mut self, source: &[u8]) { self.extend(source); }

    #[inline]
    fn put_bytes(&mut self, val: u8, cnt: usize) {
        // If the addition overflows, then the `resize` will fail.
        let new_len = self.len().saturating_add(cnt);
        self.resize(new_len, val);
    }
}
