cfg_if::cfg_if! {
    if #[cfg(feature = "malachite-bigint")] {
        mod malachite;
        pub use malachite::*;
    } else if #[cfg(feature = "num-bigint")] {
        mod num;
        pub use num::*;
    } else {
        compile_error!("Enable either the malachite-bigint or num-bigint feature");
    }
}
