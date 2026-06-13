use crate::mini_vec::MiniVec;

pub fn reverse<T>(v: &mut MiniVec<T>) {
    let n = v.len();
    for i in 0..n / 2 {
        v.swap(i, n - 1 - i);
    }
}
