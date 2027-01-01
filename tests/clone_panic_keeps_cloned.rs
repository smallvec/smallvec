//! A panicking `Clone` keeps the elements cloned so far, like `Vec`.
use {
    smallvec::SmallVec,
    std::{
        cell::Cell,
        panic::{
            catch_unwind,
            AssertUnwindSafe
        }
    }
};

thread_local! {
    static BUDGET: Cell<usize> = const { Cell::new(usize::MAX) };
}

#[derive(Debug, PartialEq)]
struct Bomb(u32);

impl Clone for Bomb {
    fn clone(&self) -> Self {
        BUDGET.with(|b| {
            if b.get() == 0 {
                panic!("clone panic");
            }
            b.set(b.get() - 1);
        });
        Bomb(self.0)
    }
}

fn values<const N: usize>(v: &SmallVec<Bomb, N>) -> Vec<u32> { v.iter().map(|b| b.0).collect() }

fn bombs(r: &[u32]) -> Vec<Bomb> { r.iter().copied().map(Bomb).collect() }

#[test]
fn clone_from_keeps_cloned() {
    let src: SmallVec<Bomb, 2> = bombs(&[5, 6, 7, 8, 9, 10]).into_iter().collect();
    let mut dst: SmallVec<Bomb, 2> = bombs(&[1, 2, 3]).into_iter().collect();
    BUDGET.with(|b| b.set(5));
    let r = catch_unwind(AssertUnwindSafe(|| dst.clone_from(&src)));
    BUDGET.with(|b| b.set(usize::MAX));
    assert!(r.is_err());
    assert_eq!(values(&dst), vec![5, 6, 7, 8, 9]);
}

#[test]
#[allow(deprecated)]
fn extend_from_slice_keeps_cloned() {
    let mut dst: SmallVec<Bomb, 2> = bombs(&[1]).into_iter().collect();
    let src = bombs(&[2, 3, 4, 5]);
    BUDGET.with(|b| b.set(3));
    let r = catch_unwind(AssertUnwindSafe(|| dst.extend_from_slice(&src)));
    BUDGET.with(|b| b.set(usize::MAX));
    assert!(r.is_err());
    assert_eq!(values(&dst), vec![1, 2, 3, 4]);
}

#[test]
fn extend_from_within_keeps_cloned() {
    let mut dst: SmallVec<Bomb, 2> = bombs(&[1, 2, 3, 4]).into_iter().collect();
    BUDGET.with(|b| b.set(2));
    let r = catch_unwind(AssertUnwindSafe(|| dst.extend_from_within(..)));
    BUDGET.with(|b| b.set(usize::MAX));
    assert!(r.is_err());
    assert_eq!(values(&dst), vec![1, 2, 3, 4, 1, 2]);
}
