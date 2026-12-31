#[cfg(feature = "strum_reexport")]
pub use strum::Display as StrumDisplay;

#[cfg(feature = "cfg_all")]
#[macro_export]
macro_rules! cfg_all {
    ($cfg:meta => {
        $($item:item)*
    }) => {
        $(
            #[cfg($cfg)]
            $item
        )*
    };
}

#[cfg(feature = "error_macro")]
pub use toolbox_macros::errors;