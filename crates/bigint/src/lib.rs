cfg_if::cfg_if! {
    if #[cfg(all(feature = "num-bigint", not(feature = "malachite-bigint")))] {
        mod num;
        pub use num::*;
    } else {
        mod malachite;
        pub use malachite::*;
    }
}
