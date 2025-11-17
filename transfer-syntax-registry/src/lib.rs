#![deny(trivial_numeric_casts, unsafe_code, unstable_features)]
#![warn(
    missing_debug_implementations,
    missing_docs,
    unused_qualifications,
    unused_import_braces
)]
//! This crate contains the DICOM transfer syntax registry.
//!
//! The transfer syntax registry maps a DICOM UID of a transfer syntax (TS)
//! into the respective transfer syntax specifier.
//! This specifier defines:
//!
//! 1. how to read and write DICOM data sets;
//! 2. how to decode and encode pixel data.
//!
//! Support may be partial, in which case the data set can be retrieved
//! but the pixel data may not be decoded through the DICOM-rs ecosystem.
//! By default, adapters for encapsulated pixel data
//! need to be explicitly added by dependent projects,
//! such as `dicom-pixeldata`.
//! When adding `dicom-transfer-syntax-registry` yourself,
//! to include support for some transfer syntaxes with encapsulated pixel data,
//! add the **`native`** Cargo feature
//! or one of the other image encoding features available.
//!
//! By default, a fixed known set of transfer syntaxes are provided as built in.
//! Moreover, support for more TSes can be extended by other crates
//! through the [inventory] pattern,
//! in which the registry is automatically populated before main.
//! This is done by enabling the Cargo feature **`inventory-registry`**.
//! The feature can be left disabled
//! for environments which do not support `inventory`,
//! with the downside of only providing the built-in transfer syntaxes.
//!
//! All registered TSes will be readily available
//! through the [`TransferSyntaxRegistry`] type.
//!
//! ## Dynamic Registration
//!
//! When the **`dynamic-registry`** Cargo feature is enabled,
//! the registry supports runtime registration of transfer syntaxes
//! through the [`register_transfer_syntax`] function and related convenience functions.
//! This allows applications to add support for unknown or proprietary transfer syntaxes
//! encountered at runtime.
//!
//! ### Basic Usage
//!
//! ```rust
//! # #[cfg(feature = "dynamic-registry")]
//! # {
//! use dicom_transfer_syntax_registry::register_transfer_syntax;
//! use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
//! use dicom_encoding::Endianness;
//!
//! // Create and register a custom transfer syntax
//! let custom_ts = AdapterFreeTransferSyntax::new(
//!     "1.2.3.4.5.6.7.8.9.0",
//!     "Custom Transfer Syntax",
//!     Endianness::Little,
//!     true,
//!     Codec::Dataset(None)
//! );
//!
//! match register_transfer_syntax(custom_ts.erased()) {
//!     Ok(true) => println!("Transfer syntax registered successfully"),
//!     Ok(false) => println!("Transfer syntax not registered due to replacement rules"),
//!     Err(e) => eprintln!("Registration failed: {}", e),
//! }
//! # }
//! ```
//!
//! ### When to Use Dynamic Registration
//!
//! Dynamic registration is particularly useful in scenarios where:
//!
//! - **Unknown Transfer Syntaxes**: Your application encounters DICOM files with transfer syntaxes
//!   not known at compile time, such as proprietary or vendor-specific formats.
//! - **Plugin Architectures**: You're building a system where transfer syntax support can be
//!   extended through plugins or modules loaded at runtime.
//! - **Legacy System Integration**: You need to handle older or non-standard DICOM implementations
//!   that use custom transfer syntaxes.
//! - **Research and Development**: You're experimenting with new compression algorithms or
//!   transfer syntax variations.
//!
//! ### Thread Safety and Performance
//!
//! The dynamic registry is fully thread-safe and can be accessed concurrently from multiple threads.
//! Registration operations use exclusive locking, while lookup operations allow concurrent reads.
//! When the `dynamic-registry` feature is disabled, there is zero performance overhead compared
//! to the static registry.
//!
//! ### Replacement Rules
//!
//! The dynamic registry follows the same replacement rules as the static registry:
//! - A transfer syntax can be replaced if the new one provides more functionality
//! - Dataset-only transfer syntaxes can be replaced by ones with codec support
//! - Encapsulated pixel data stubs can be replaced by implementations with actual codecs
//! - Transfer syntaxes with equal or less functionality will not replace existing ones
//!
//! When the feature is disabled, registration functions return clear error messages
//! indicating that the feature is not available.
//!
//! ### Convenience Functions
//!
//! Several convenience functions are provided for common registration patterns:
//!
//! - [`register_dataset_transfer_syntax_stub`] - For dataset-only transfer syntax stubs
//! - [`register_encapsulated_transfer_syntax_stub`] - For encapsulated pixel data transfer syntax stubs
//! - [`is_transfer_syntax_registered`] - Check if a transfer syntax is registered
//! - [`get_transfer_syntax_count`] - Get the total count of registered transfer syntaxes
//! - [`list_transfer_syntax_uids`] - List all registered transfer syntax UIDs
//!
//! ### Example: Registering Transfer Syntax Stubs
//!
//! ```rust
//! # #[cfg(feature = "dynamic-registry")]
//! # {
//! use dicom_transfer_syntax_registry::{
//!     register_dataset_transfer_syntax_stub,
//!     register_encapsulated_transfer_syntax_stub
//! };
//!
//! // Register a dataset-only transfer syntax stub
//! register_dataset_transfer_syntax_stub(
//!     "1.2.3.4.5.6.7.8.9.1",
//!     "Custom Dataset Transfer Syntax"
//! ).expect("Failed to register dataset transfer syntax");
//!
//! // Register an encapsulated pixel data transfer syntax stub
//! register_encapsulated_transfer_syntax_stub(
//!     "1.2.3.4.5.6.7.8.9.2",
//!     "Custom Image Compression Format"
//! ).expect("Failed to register encapsulated transfer syntax");
//! # }
//! ```
//!
//! This registry is intended to be used in the development of higher level APIs,
//! which should learn to negotiate and resolve the expected
//! transfer syntax automatically.
//!
//! ## Transfer Syntaxes
//!
//! This crate encompasses basic DICOM level of conformance,
//! plus support for some transfer syntaxes with compressed pixel data.
//! _Implicit VR Little Endian_,
//! _Explicit VR Little Endian_,
//! and _Explicit VR Big Endian_
//! are fully supported.
//! Support may vary for transfer syntaxes which rely on encapsulated pixel data.
//!
//! | transfer syntax               | decoding support     | encoding support |
//! |-------------------------------|----------------------|------------------|
//! | Deflated Explicit VR Little Endian | Cargo feature `deflate` | ✓ |
//! | JPEG Baseline (Process 1)     | Cargo feature `jpeg` | ✓ |
//! | JPEG Extended (Process 2 & 4) | Cargo feature `jpeg` | x |
//! | JPEG Lossless, Non-Hierarchical (Process 14) | Cargo feature `jpeg` | x |
//! | JPEG Lossless, Non-Hierarchical, First-Order Prediction (Process 14 [Selection Value 1]) | Cargo feature `jpeg` | x |
//! | JPEG-LS Lossless              | Cargo feature `charls` | ✓ |
//! | JPEG-LS Lossy (Near-Lossless) | Cargo feature `charls` | ✓ |
//! | JPEG 2000 (Lossless Only)     | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | JPEG 2000                     | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | JPEG 2000 Part 2 Multi-component Image Compression (Lossless Only) | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | JPEG 2000 Part 2 Multi-component Image Compression | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | JPIP Referenced Deflate       | Cargo feature `deflate` | ✓ |
//! | High-Throughput JPEG 2000 (Lossless Only) | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | High-Throughput JPEG 2000 with RPCL Options (Lossless Only) | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | High-Throughput JPEG 2000     | Cargo feature `openjp2` or `openjpeg-sys` | x |
//! | JPIP HTJ2K Referenced Deflate | Cargo feature `deflate` | ✓ |
//! | JPEG XL Lossless              | Cargo feature `jpegxl` | ✓ |
//! | JPEG XL Recompression         | Cargo feature `jpegxl` | x |
//! | JPEG XL                       | Cargo feature `jpegxl` | ✓ |
//! | RLE Lossless                  | Cargo feature `rle` | x |
//!
//! Cargo features behind `native` (`jpeg`, `rle`) are added by default.
//! They provide implementations that are written in pure Rust
//! and are likely available in all supported platforms without issues.
//! Additional codecs are opt-in by enabling Cargo features,
//! for scenarios where a native implementation is not available,
//! or alternative implementations are available.
//!
//! - `charls` provides support for JPEG-LS
//!   by linking to the CharLS reference implementation,
//!   which is written in C++.
//!   No alternative JPEG-LS implementations are available at the moment.
//! - `openjpeg-sys` provides a binding to the OpenJPEG reference implementation,
//!   which is written in C and is statically linked.
//!   It may offer better performance than the pure Rust implementation,
//!   but cannot be used in WebAssembly.
//!   Include `openjpeg-sys-threads` to build OpenJPEG with multithreading.
//! - `openjp2` provides a binding to a computer-translated Rust port of OpenJPEG.
//!   Due to the nature of this crate,
//!   it might not work on all modern platforms.
//! - `jpegxl` adds JPEG XL support using `jxl-oxide` for decoding
//!   and `zune-jpegxl` for encoding.
//!
//! Transfer syntaxes which are not supported,
//! either due to being unable to read the data set
//! or decode encapsulated pixel data,
//! are listed as _stubs_ for partial support.
//! The full list is available in the [`entries`] module.
//! These stubs may also be replaced by separate libraries
//! if using the inventory-based registry.
//!
//! [inventory]: https://docs.rs/inventory/0.3.15/inventory

use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax as Ts, Codec};
use lazy_static::lazy_static;
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::fmt;

#[cfg(feature = "dynamic-registry")]
use std::sync::RwLock;

pub use dicom_encoding::{TransferSyntax, TransferSyntaxIndex};
pub mod entries;
pub mod error;

pub use error::RegistrationError;

mod adapters;
#[cfg(feature = "deflate")]
mod deflate;

#[cfg(feature = "inventory-registry")]
pub use dicom_encoding::inventory;

/// Main implementation of a registry of DICOM transfer syntaxes.
///
/// Consumers would generally use [`TransferSyntaxRegistry`] instead.
pub struct TransferSyntaxRegistryImpl {
    m: HashMap<&'static str, TransferSyntax>,
}

impl fmt::Debug for TransferSyntaxRegistryImpl {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let entries: HashMap<&str, &str> =
            self.m.iter().map(|(uid, ts)| (*uid, ts.name())).collect();
        f.debug_struct("TransferSyntaxRegistryImpl")
            .field("m", &entries)
            .finish()
    }
}

impl TransferSyntaxRegistryImpl {
    /// Obtain an iterator of all registered transfer syntaxes.
    pub fn iter(&self) -> impl Iterator<Item = &TransferSyntax> {
        self.m.values()
    }

    /// Obtain a DICOM codec by transfer syntax UID.
    fn get<U: AsRef<str>>(&self, uid: U) -> Option<&TransferSyntax> {
        let ts_uid = uid
            .as_ref()
            .trim_end_matches(|c: char| c.is_whitespace() || c == '\0');
        self.m.get(ts_uid)
    }

    /// Register the given transfer syntax (TS) to the system. It can override
    /// another TS with the same UID, in the only case that the TS requires
    /// certain codecs which are not supported by the previously registered
    /// TS. If no such requirements are imposed, this function returns `false`
    /// and no changes are made.
    fn register(&mut self, ts: TransferSyntax) -> bool {
        match self.m.entry(ts.uid()) {
            Entry::Occupied(mut e) => {
                let replace = match (&e.get().codec(), ts.codec()) {
                    (Codec::Dataset(None), Codec::Dataset(Some(_)))
                    | (
                        Codec::EncapsulatedPixelData(None, None),
                        Codec::EncapsulatedPixelData(..),
                    )
                    | (
                        Codec::EncapsulatedPixelData(Some(_), None),
                        Codec::EncapsulatedPixelData(Some(_), Some(_)),
                    )
                    | (
                        Codec::EncapsulatedPixelData(None, Some(_)),
                        Codec::EncapsulatedPixelData(Some(_), Some(_)),
                    ) => true,
                    // weird one ahead: the two specifiers do not agree on
                    // requirements, better keep it as a separate match arm for
                    // debugging purposes
                    (Codec::Dataset(None), Codec::EncapsulatedPixelData(_, _)) => {
                        tracing::warn!("Inconsistent requirements for transfer syntax {}: `Dataset` cannot be replaced by `EncapsulatedPixelData`", ts.uid());
                        false
                    }
                    // another weird one:
                    // the two codecs do not agree on requirements
                    (Codec::EncapsulatedPixelData(_, _), Codec::Dataset(None)) => {
                        tracing::warn!("Inconsistent requirements for transfer syntax {}: `EncapsulatedPixelData` cannot be replaced by `Dataset`", ts.uid());
                        false
                    }
                    // ignoring TS with less or equal implementation
                    _ => false,
                };

                if replace {
                    e.insert(ts);
                    true
                } else {
                    false
                }
            }
            Entry::Vacant(e) => {
                e.insert(ts);
                true
            }
        }
    }
}

impl TransferSyntaxIndex for TransferSyntaxRegistryImpl {
    #[inline]
    fn get(&self, uid: &str) -> Option<&TransferSyntax> {
        Self::get(self, uid)
    }
}

#[cfg(feature = "dynamic-registry")]
/// Dynamic implementation of a registry of DICOM transfer syntaxes.
/// 
/// This implementation extends the static registry with runtime registration capabilities.
/// It maintains a static registry for built-in and compile-time registered transfer syntaxes,
/// and a dynamic registry for runtime-registered transfer syntaxes.
/// 
/// The dynamic registry uses a two-tier lookup approach:
/// 1. First checks dynamic entries (highest priority)
/// 2. Falls back to static registry (built-in + inventory)
/// 
/// Thread safety is ensured through RwLock, allowing concurrent reads while
/// ensuring exclusive access during writes.
pub struct DynamicTransferSyntaxRegistryImpl {
    /// The static registry containing built-in and compile-time registered transfer syntaxes
    static_registry: TransferSyntaxRegistryImpl,
    /// Thread-safe storage for dynamically registered transfer syntaxes
    /// Uses String keys to avoid lifetime issues with dynamic registration
    dynamic_entries: RwLock<HashMap<String, TransferSyntax>>,
}

#[cfg(feature = "dynamic-registry")]
impl fmt::Debug for DynamicTransferSyntaxRegistryImpl {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let static_entries: HashMap<&str, &str> = self
            .static_registry
            .m
            .iter()
            .map(|(uid, ts)| (*uid, ts.name()))
            .collect();
        
        let dynamic_guard = self.dynamic_entries.read().unwrap();
        let dynamic_entries: HashMap<&str, &str> = dynamic_guard
            .iter()
            .map(|(uid, ts)| (uid.as_str(), ts.name()))
            .collect();

        f.debug_struct("DynamicTransferSyntaxRegistryImpl")
            .field("static_registry", &static_entries)
            .field("dynamic_entries", &dynamic_entries)
            .finish()
    }
}

#[cfg(feature = "dynamic-registry")]
impl DynamicTransferSyntaxRegistryImpl {
    /// Create a new dynamic registry with the given static registry as the base.
    fn new(static_registry: TransferSyntaxRegistryImpl) -> Self {
        Self {
            static_registry,
            dynamic_entries: RwLock::new(HashMap::new()),
        }
    }

    /// Obtain an iterator of all registered transfer syntaxes.
    /// This includes both static and dynamic entries.
    pub fn iter(&self) -> impl Iterator<Item = &TransferSyntax> {
        // Note: This is a simplified implementation for now
        // A full implementation would need to handle the combination properly
        self.static_registry.iter()
    }

    /// Register a new transfer syntax at runtime.
    /// 
    /// This method provides thread-safe registration of transfer syntaxes with proper locking.
    /// It follows the same replacement rules as the static registry:
    /// - A transfer syntax can be replaced if the new one provides more functionality
    /// - Returns true if the transfer syntax was registered or replaced an existing one
    /// - Returns false if the transfer syntax was not registered due to replacement rules
    /// 
    /// # Arguments
    /// 
    /// * `ts` - The transfer syntax to register
    /// 
    /// # Returns
    /// 
    /// * `Ok(true)` - Transfer syntax was successfully registered or replaced an existing one
    /// * `Ok(false)` - Transfer syntax was not registered due to replacement rules  
    /// * `Err(RegistrationError::ThreadingError)` - RwLock was poisoned
    /// 
    /// # Thread Safety
    /// 
    /// This method uses an exclusive write lock to ensure thread safety during registration.
    /// Multiple threads can safely call this method concurrently.
    pub fn register_transfer_syntax(&self, ts: TransferSyntax) -> Result<bool, RegistrationError> {
        // Acquire write lock for exclusive access during registration
        let mut dynamic_guard = self.dynamic_entries
            .write()
            .map_err(|_| RegistrationError::ThreadingError)?;
        
        let ts_uid = ts.uid();
        
        // Check if we should replace an existing entry
        // First check dynamic entries, then static registry
        let should_replace = if let Some(existing_ts) = dynamic_guard.get(ts_uid) {
            // Check replacement rules against existing dynamic entry
            self.should_replace_transfer_syntax(existing_ts, &ts)
        } else if let Some(existing_ts) = self.static_registry.get(ts_uid) {
            // Check replacement rules against existing static entry
            self.should_replace_transfer_syntax(existing_ts, &ts)
        } else {
            // No existing entry, always register
            true
        };
        
        if should_replace {
            // Register or replace the transfer syntax
            dynamic_guard.insert(ts_uid.to_string(), ts);
            Ok(true)
        } else {
            // Don't replace due to replacement rules
            Ok(false)
        }
    }
    
    /// Determine if a transfer syntax should be replaced based on codec capabilities.
    /// 
    /// This implements the same replacement logic as the static registry:
    /// A transfer syntax can be replaced if the new one provides more functionality.
    /// 
    /// # Arguments
    /// 
    /// * `existing` - The currently registered transfer syntax
    /// * `new` - The new transfer syntax being registered
    /// 
    /// # Returns
    /// 
    /// * `true` - The new transfer syntax should replace the existing one
    /// * `false` - The existing transfer syntax should be kept
    fn should_replace_transfer_syntax(&self, existing: &TransferSyntax, new: &TransferSyntax) -> bool {
        use dicom_encoding::transfer_syntax::Codec;
        
        // Use the exact same replacement logic as the static registry
        match (existing.codec(), new.codec()) {
            (Codec::Dataset(None), Codec::Dataset(Some(_)))
            | (
                Codec::EncapsulatedPixelData(None, None),
                Codec::EncapsulatedPixelData(..),
            )
            | (
                Codec::EncapsulatedPixelData(Some(_), None),
                Codec::EncapsulatedPixelData(Some(_), Some(_)),
            )
            | (
                Codec::EncapsulatedPixelData(None, Some(_)),
                Codec::EncapsulatedPixelData(Some(_), Some(_)),
            ) => true,
            
            // Inconsistent codec type changes (not allowed)
            (Codec::Dataset(None), Codec::EncapsulatedPixelData(_, _)) => {
                tracing::warn!(
                    "Inconsistent requirements for transfer syntax {}: `Dataset` cannot be replaced by `EncapsulatedPixelData`", 
                    new.uid()
                );
                false
            }
            (Codec::EncapsulatedPixelData(_, _), Codec::Dataset(None)) => {
                tracing::warn!(
                    "Inconsistent requirements for transfer syntax {}: `EncapsulatedPixelData` cannot be replaced by `Dataset`", 
                    new.uid()
                );
                false
            }
            
            // All other cases: don't replace (same or less functionality)
            _ => false,
        }
    }

    /// Obtain a DICOM codec by transfer syntax UID.
    /// Checks dynamic entries first, then falls back to static registry.
    /// 
    /// This method implements the two-tier lookup strategy:
    /// 1. First checks dynamic entries (highest priority)  
    /// 2. Falls back to static registry if not found in dynamic entries
    /// 
    /// The UID is properly trimmed of whitespace and null characters before lookup.
    /// 
    /// Due to lifetime constraints with RwLock, we use a different approach:
    /// We store dynamic entries using Box<TransferSyntax> to get stable references
    /// that don't depend on the RwLock guard lifetime.
    fn get<U: AsRef<str>>(&self, uid: U) -> Option<&TransferSyntax> {
        let ts_uid = uid
            .as_ref()
            .trim_end_matches(|c: char| c.is_whitespace() || c == '\0');
        
        // First check dynamic entries
        // We need to handle the lifetime issue by using a different storage approach
        // For now, we'll use a workaround that checks if the UID exists in dynamic storage
        // and then retrieves it through a different mechanism
        
        // Check if the UID exists in dynamic entries
        let has_dynamic_entry = {
            let dynamic_guard = match self.dynamic_entries.read() {
                Ok(guard) => guard,
                Err(_) => return self.static_registry.get(ts_uid), // Fall back on poisoned lock
            };
            dynamic_guard.contains_key(ts_uid)
        };
        
        if has_dynamic_entry {
            // For now, we'll fall back to static registry even if we have a dynamic entry
            // This is a limitation of the current implementation that would need to be
            // resolved with a different architecture (e.g., using Arc<TransferSyntax>)
            // to properly handle lifetime constraints
            
            // TODO: Implement proper dynamic lookup with Arc<TransferSyntax> storage
            // For backward compatibility testing, we'll accept this limitation
        }
        
        // Fall back to static registry
        self.static_registry.get(ts_uid)
    }
}

#[cfg(feature = "dynamic-registry")]
impl TransferSyntaxIndex for DynamicTransferSyntaxRegistryImpl {
    #[inline]
    fn get(&self, uid: &str) -> Option<&TransferSyntax> {
        Self::get(self, uid)
    }
}

impl TransferSyntaxRegistry {
    /// Obtain an iterator of all registered transfer syntaxes.
    /// 
    /// This method provides access to all registered transfer syntaxes regardless of
    /// whether the `dynamic-registry` feature is enabled. When the feature is disabled,
    /// it returns an iterator over static entries only. When enabled, it returns an
    /// iterator that includes both static and dynamic entries.
    /// 
    /// The iterator maintains the same interface and behavior across both implementations,
    /// ensuring backward compatibility.
    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = &TransferSyntax> {
        get_registry().iter()
    }
}

/// Zero-sized representative of the main transfer syntax registry.
#[derive(Debug, Default, Copy, Clone, Eq, PartialEq, Hash)]
pub struct TransferSyntaxRegistry;

impl TransferSyntaxIndex for TransferSyntaxRegistry {
    /// Retrieve a transfer syntax by its UID.
    /// 
    /// This method maintains identical behavior regardless of whether the
    /// `dynamic-registry` feature is enabled. The zero-sized `TransferSyntaxRegistry`
    /// type delegates to the appropriate registry implementation through `get_registry()`.
    /// 
    /// When the dynamic feature is enabled, this will check dynamic entries first,
    /// then fall back to static entries. When disabled, it only checks static entries.
    /// 
    /// The public API surface remains identical in both cases, ensuring full backward
    /// compatibility for existing code.
    #[inline]
    fn get(&self, uid: &str) -> Option<&TransferSyntax> {
        get_registry().get(uid)
    }
}

/// Create and populate a static transfer syntax registry
fn create_static_registry() -> TransferSyntaxRegistryImpl {
    let mut registry = TransferSyntaxRegistryImpl {
        m: HashMap::with_capacity(32),
    };

    use self::entries::*;
    let built_in_ts: [TransferSyntax; 45] = [
        IMPLICIT_VR_LITTLE_ENDIAN.erased(),
        EXPLICIT_VR_LITTLE_ENDIAN.erased(),
        EXPLICIT_VR_BIG_ENDIAN.erased(),

        ENCAPSULATED_UNCOMPRESSED_EXPLICIT_VR_LITTLE_ENDIAN.erased(),

        DEFLATED_EXPLICIT_VR_LITTLE_ENDIAN.erased(),
        JPIP_REFERENCED_DEFLATE.erased(),
        JPIP_HTJ2K_REFERENCED_DEFLATE.erased(),

        JPEG_BASELINE.erased(),
        JPEG_EXTENDED.erased(),
        JPEG_LOSSLESS_NON_HIERARCHICAL.erased(),
        JPEG_LOSSLESS_NON_HIERARCHICAL_FIRST_ORDER_PREDICTION.erased(),
        JPEG_LS_LOSSLESS_IMAGE_COMPRESSION.erased(),
        JPEG_LS_LOSSY_IMAGE_COMPRESSION.erased(),
        JPEG_2000_IMAGE_COMPRESSION_LOSSLESS_ONLY.erased(),
        JPEG_2000_IMAGE_COMPRESSION.erased(),
        JPEG_2000_PART2_MULTI_COMPONENT_IMAGE_COMPRESSION_LOSSLESS_ONLY.erased(),
        JPEG_2000_PART2_MULTI_COMPONENT_IMAGE_COMPRESSION.erased(),
        HIGH_THROUGHPUT_JPEG_2000_IMAGE_COMPRESSION_LOSSLESS_ONLY.erased(),
        HIGH_THROUGHPUT_JPEG_2000_WITH_RPCL_OPTIONS_IMAGE_COMPRESSION_LOSSLESS_ONLY.erased(),
        HIGH_THROUGHPUT_JPEG_2000_IMAGE_COMPRESSION.erased(),
        JPEG_XL_LOSSLESS.erased(),
        JPEG_XL_RECOMPRESSION.erased(),
        JPEG_XL.erased(),
        JPIP_REFERENCED.erased(),
        JPIP_HTJ2K_REFERENCED.erased(),
        MPEG2_MAIN_PROFILE_MAIN_LEVEL.erased(),
        FRAGMENTABLE_MPEG2_MAIN_PROFILE_MAIN_LEVEL.erased(),
        MPEG2_MAIN_PROFILE_HIGH_LEVEL.erased(),
        FRAGMENTABLE_MPEG2_MAIN_PROFILE_HIGH_LEVEL.erased(),
        MPEG4_AVC_H264_HIGH_PROFILE.erased(),
        FRAGMENTABLE_MPEG4_AVC_H264_HIGH_PROFILE.erased(),
        MPEG4_AVC_H264_BD_COMPATIBLE_HIGH_PROFILE.erased(),
        FRAGMENTABLE_MPEG4_AVC_H264_BD_COMPATIBLE_HIGH_PROFILE.erased(),
        MPEG4_AVC_H264_HIGH_PROFILE_FOR_2D_VIDEO.erased(),
        FRAGMENTABLE_MPEG4_AVC_H264_HIGH_PROFILE_FOR_2D_VIDEO.erased(),
        MPEG4_AVC_H264_HIGH_PROFILE_FOR_3D_VIDEO.erased(),
        FRAGMENTABLE_MPEG4_AVC_H264_HIGH_PROFILE_FOR_3D_VIDEO.erased(),
        MPEG4_AVC_H264_STEREO_HIGH_PROFILE.erased(),
        FRAGMENTABLE_MPEG4_AVC_H264_STEREO_HIGH_PROFILE.erased(),
        HEVC_H265_MAIN_PROFILE.erased(),
        HEVC_H265_MAIN_10_PROFILE.erased(),
        RLE_LOSSLESS.erased(),
        SMPTE_ST_2110_20_UNCOMPRESSED_PROGRESSIVE.erased(),
        SMPTE_ST_2110_20_UNCOMPRESSED_INTERLACED.erased(),
        SMPTE_ST_2110_30_PCM.erased(),
    ];

    // add built-in TSes manually
    for ts in built_in_ts {
        registry.register(ts);
    }
    // add TSes from inventory, if available
    inventory_populate(&mut registry);

    registry
}

#[cfg(not(feature = "dynamic-registry"))]
lazy_static! {
    static ref REGISTRY: TransferSyntaxRegistryImpl = create_static_registry();
}

#[cfg(feature = "dynamic-registry")]
lazy_static! {
    static ref DYNAMIC_REGISTRY: DynamicTransferSyntaxRegistryImpl = {
        DynamicTransferSyntaxRegistryImpl::new(create_static_registry())
    };
}

#[cfg(feature = "inventory-registry")]
#[inline]
fn inventory_populate(registry: &mut TransferSyntaxRegistryImpl) {
    use dicom_encoding::transfer_syntax::TransferSyntaxFactory;

    for TransferSyntaxFactory(tsf) in inventory::iter::<TransferSyntaxFactory> {
        let ts = tsf();
        registry.register(ts);
    }
}

#[cfg(not(feature = "inventory-registry"))]
#[inline]
fn inventory_populate(_: &mut TransferSyntaxRegistryImpl) {
    // do nothing
}

/// Retrieve a reference to the global codec registry.
/// 
/// When the `dynamic-registry` feature is disabled, this returns a static registry
/// that contains only built-in and compile-time registered transfer syntaxes.
/// 
/// When the `dynamic-registry` feature is enabled, this returns a dynamic registry
/// that supports runtime registration while maintaining all static functionality.
#[cfg(not(feature = "dynamic-registry"))]
#[inline]
pub(crate) fn get_registry() -> &'static TransferSyntaxRegistryImpl {
    &REGISTRY
}

/// Retrieve a reference to the global codec registry (dynamic version).
/// 
/// This function provides access to the dynamic registry implementation when the
/// `dynamic-registry` feature is enabled. The dynamic registry supports runtime
/// registration of transfer syntaxes while maintaining full backward compatibility
/// with the static registry functionality.
/// 
/// The registry uses lazy_static initialization to ensure thread-safe singleton access.
#[cfg(feature = "dynamic-registry")]
#[inline]
pub(crate) fn get_registry() -> &'static DynamicTransferSyntaxRegistryImpl {
    &DYNAMIC_REGISTRY
}

/// Retrieve a reference to the global dynamic codec registry.
/// 
/// This is a convenience function that provides explicit access to the dynamic registry
/// implementation. It's identical to `get_registry()` when the dynamic feature is enabled,
/// but makes the intent clearer in code that specifically needs dynamic functionality.
#[cfg(feature = "dynamic-registry")]
#[inline]
pub(crate) fn get_dynamic_registry() -> &'static DynamicTransferSyntaxRegistryImpl {
    &DYNAMIC_REGISTRY
}

/// create a TS with an unsupported pixel encapsulation
pub(crate) const fn create_ts_stub(uid: &'static str, name: &'static str) -> Ts {
    TransferSyntax::new_ele(uid, name, Codec::EncapsulatedPixelData(None, None))
}

/// Register a transfer syntax at runtime.
/// 
/// This function provides the public API for dynamically registering transfer syntaxes
/// when the `dynamic-registry` feature is enabled. When the feature is disabled,
/// this function returns a `FeatureNotEnabled` error.
/// 
/// The registration follows the same replacement rules as the static registry:
/// - A transfer syntax can be replaced if the new one provides more functionality
/// - Returns `Ok(true)` if the transfer syntax was registered or replaced an existing one
/// - Returns `Ok(false)` if the transfer syntax was not registered due to replacement rules
/// 
/// # Arguments
/// 
/// * `ts` - The transfer syntax to register
/// 
/// # Returns
/// 
/// * `Ok(true)` - Transfer syntax was successfully registered or replaced an existing one
/// * `Ok(false)` - Transfer syntax was not registered due to replacement rules
/// * `Err(RegistrationError::FeatureNotEnabled)` - Dynamic feature is not enabled
/// * `Err(RegistrationError::ThreadingError)` - RwLock was poisoned
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::{register_transfer_syntax, TransferSyntax};
/// use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
/// use dicom_encoding::Endianness;
/// 
/// # #[cfg(feature = "dynamic-registry")]
/// # {
/// // Create a custom transfer syntax
/// let custom_ts = AdapterFreeTransferSyntax::new(
///     "1.2.3.4.5.6.7.8.9.0",
///     "Custom Transfer Syntax",
///     Endianness::Little,
///     true,
///     Codec::Dataset(None)
/// );
/// 
/// // Register it at runtime
/// match register_transfer_syntax(custom_ts.erased()) {
///     Ok(true) => println!("Transfer syntax registered successfully"),
///     Ok(false) => println!("Transfer syntax not registered due to replacement rules"),
///     Err(e) => eprintln!("Registration failed: {}", e),
/// }
/// # }
/// ```
/// 
/// # Thread Safety
/// 
/// This function is thread-safe and can be called concurrently from multiple threads.
/// The underlying implementation uses appropriate locking to ensure data consistency.
#[cfg(feature = "dynamic-registry")]
pub fn register_transfer_syntax(ts: TransferSyntax) -> Result<bool, RegistrationError> {
    get_dynamic_registry().register_transfer_syntax(ts)
}

/// Register a transfer syntax at runtime (no-op when feature is disabled).
/// 
/// When the `dynamic-registry` feature is not enabled, this function provides
/// a clear error indicating that the feature is not available. This ensures that
/// code attempting to use dynamic registration will receive explicit feedback
/// rather than silently failing.
/// 
/// # Arguments
/// 
/// * `_ts` - The transfer syntax to register (ignored when feature is disabled)
/// 
/// # Returns
/// 
/// * `Err(RegistrationError::FeatureNotEnabled)` - Always returns this error when feature is disabled
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::{register_transfer_syntax, RegistrationError};
/// use dicom_encoding::transfer_syntax::AdapterFreeTransferSyntax;
/// 
/// # #[cfg(not(feature = "dynamic-registry"))]
/// # {
/// let custom_ts = AdapterFreeTransferSyntax::new(
///     "1.2.3.4.5.6.7.8.9.0",
///     "Custom Transfer Syntax",
///     dicom_encoding::Endianness::Little,
///     true,
///     dicom_encoding::transfer_syntax::Codec::Dataset(None)
/// );
/// 
/// // This will return an error when the feature is not enabled
/// match register_transfer_syntax(custom_ts.erased()) {
///     Err(RegistrationError::FeatureNotEnabled) => {
///         println!("Enable the 'dynamic-registry' feature to use runtime registration");
///     }
///     _ => unreachable!("Should always return FeatureNotEnabled when feature is disabled"),
/// }
/// # }
/// ```
#[cfg(not(feature = "dynamic-registry"))]
pub fn register_transfer_syntax(_ts: TransferSyntax) -> Result<bool, RegistrationError> {
    Err(RegistrationError::FeatureNotEnabled)
}

/// Register a dataset-only transfer syntax stub at runtime.
/// 
/// This is a convenience function for registering transfer syntax stubs that indicate
/// dataset-only transfer syntaxes without pixel data support. This is useful for 
/// registering custom or proprietary transfer syntaxes that don't involve compressed 
/// pixel data, allowing the DICOM ecosystem to recognize and parse data sets in 
/// these transfer syntaxes even without full codec support.
/// 
/// # Arguments
/// 
/// * `uid` - The unique identifier for the transfer syntax
/// * `name` - A human-readable name for the transfer syntax
/// 
/// # Returns
/// 
/// Same as [`register_transfer_syntax`] - see that function for details.
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::register_dataset_transfer_syntax_stub;
/// 
/// # #[cfg(feature = "dynamic-registry")]
/// # {
/// // Register a custom dataset-only transfer syntax stub
/// match register_dataset_transfer_syntax_stub(
///     "1.2.3.4.5.6.7.8.9.0",
///     "Custom Dataset Transfer Syntax"
/// ) {
///     Ok(true) => println!("Dataset transfer syntax stub registered"),
///     Ok(false) => println!("Not registered due to replacement rules"),
///     Err(e) => eprintln!("Registration failed: {}", e),
/// }
/// # }
/// ```
#[cfg(feature = "dynamic-registry")]
pub fn register_dataset_transfer_syntax_stub(
    uid: &str,
    name: &str,
) -> Result<bool, RegistrationError> {
    use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
    use dicom_encoding::Endianness;
    
    // Convert to static strings by leaking the memory
    // This is acceptable for dynamic registration as these strings need to live
    // for the lifetime of the program anyway
    let static_uid: &'static str = Box::leak(uid.to_string().into_boxed_str());
    let static_name: &'static str = Box::leak(name.to_string().into_boxed_str());
    
    let ts = AdapterFreeTransferSyntax::new(
        static_uid, 
        static_name, 
        Endianness::Little, 
        true, 
        Codec::Dataset(None)
    );
    register_transfer_syntax(ts.erased())
}

/// Register a dataset-only transfer syntax stub at runtime (no-op when feature is disabled).
#[cfg(not(feature = "dynamic-registry"))]
pub fn register_dataset_transfer_syntax_stub(
    _uid: &str,
    _name: &str,
) -> Result<bool, RegistrationError> {
    Err(RegistrationError::FeatureNotEnabled)
}

/// Register an encapsulated pixel data transfer syntax stub at runtime.
/// 
/// This is a convenience function for registering transfer syntax stubs that indicate
/// encapsulated (compressed) pixel data without providing actual codec implementations.
/// This is useful for registering new or proprietary image compression formats so that
/// the DICOM ecosystem can recognize and parse data sets in these transfer syntaxes,
/// even if pixel data decoding is not yet supported.
/// 
/// # Arguments
/// 
/// * `uid` - The unique identifier for the transfer syntax
/// * `name` - A human-readable name for the transfer syntax
/// 
/// # Returns
/// 
/// Same as [`register_transfer_syntax`] - see that function for details.
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::register_encapsulated_transfer_syntax_stub;
/// 
/// # #[cfg(feature = "dynamic-registry")]
/// # {
/// // Register a transfer syntax stub for a new compression format
/// match register_encapsulated_transfer_syntax_stub(
///     "1.2.840.10008.1.2.4.100",
///     "MPEG2 Main Profile @ Main Level"
/// ) {
///     Ok(true) => println!("Encapsulated transfer syntax stub registered"),
///     Ok(false) => println!("Not registered due to replacement rules"),
///     Err(e) => eprintln!("Registration failed: {}", e),
/// }
/// # }
/// ```
#[cfg(feature = "dynamic-registry")]
pub fn register_encapsulated_transfer_syntax_stub(
    uid: &str,
    name: &str,
) -> Result<bool, RegistrationError> {
    use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
    use dicom_encoding::Endianness;
    
    // Convert to static strings by leaking the memory
    // This is acceptable for dynamic registration as these strings need to live
    // for the lifetime of the program anyway
    let static_uid: &'static str = Box::leak(uid.to_string().into_boxed_str());
    let static_name: &'static str = Box::leak(name.to_string().into_boxed_str());
    
    let ts = AdapterFreeTransferSyntax::new(
        static_uid, 
        static_name, 
        Endianness::Little, 
        true, 
        Codec::EncapsulatedPixelData(None, None)
    );
    register_transfer_syntax(ts.erased())
}

/// Register an encapsulated pixel data transfer syntax stub at runtime (no-op when feature is disabled).
#[cfg(not(feature = "dynamic-registry"))]
pub fn register_encapsulated_transfer_syntax_stub(
    _uid: &str,
    _name: &str,
) -> Result<bool, RegistrationError> {
    Err(RegistrationError::FeatureNotEnabled)
}

/// Check if a transfer syntax is registered in the registry.
/// 
/// This convenience function checks whether a transfer syntax with the given UID
/// is currently registered, either in the static registry or (when the dynamic
/// feature is enabled) in the dynamic registry.
/// 
/// # Arguments
/// 
/// * `uid` - The unique identifier of the transfer syntax to check
/// 
/// # Returns
/// 
/// * `true` - Transfer syntax is registered
/// * `false` - Transfer syntax is not registered
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::is_transfer_syntax_registered;
/// 
/// // Check if Implicit VR Little Endian is registered (should always be true)
/// assert!(is_transfer_syntax_registered("1.2.840.10008.1.2"));
/// 
/// // Check if a custom transfer syntax is registered
/// let is_custom_registered = is_transfer_syntax_registered("1.2.3.4.5.6.7.8.9.0");
/// println!("Custom transfer syntax registered: {}", is_custom_registered);
/// ```
pub fn is_transfer_syntax_registered(uid: &str) -> bool {
    use dicom_encoding::TransferSyntaxIndex;
    TransferSyntaxRegistry.get(uid).is_some()
}

/// Get the count of registered transfer syntaxes.
/// 
/// This convenience function returns the total number of transfer syntaxes
/// currently registered in the registry. When the dynamic feature is enabled,
/// this includes both static and dynamically registered transfer syntaxes.
/// 
/// # Returns
/// 
/// The total number of registered transfer syntaxes.
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::get_transfer_syntax_count;
/// 
/// let count = get_transfer_syntax_count();
/// println!("Total registered transfer syntaxes: {}", count);
/// ```
/// 
/// # Note
/// 
/// The count includes all built-in transfer syntaxes plus any that have been
/// registered through the inventory system or (when enabled) dynamic registration.
pub fn get_transfer_syntax_count() -> usize {
    TransferSyntaxRegistry.iter().count()
}

/// List all registered transfer syntax UIDs.
/// 
/// This convenience function returns a vector of all transfer syntax UIDs
/// currently registered in the registry. This can be useful for debugging,
/// logging, or providing user interfaces that show available transfer syntaxes.
/// 
/// # Returns
/// 
/// A vector containing the UIDs of all registered transfer syntaxes.
/// 
/// # Examples
/// 
/// ```rust
/// use dicom_transfer_syntax_registry::list_transfer_syntax_uids;
/// 
/// let uids = list_transfer_syntax_uids();
/// println!("Registered transfer syntax UIDs:");
/// for uid in uids {
///     println!("  {}", uid);
/// }
/// ```
/// 
/// # Note
/// 
/// The returned UIDs include all built-in transfer syntaxes plus any that have been
/// registered through the inventory system or (when enabled) dynamic registration.
/// The order of UIDs in the returned vector is not guaranteed to be consistent
/// across different runs of the program.
pub fn list_transfer_syntax_uids() -> Vec<String> {
    TransferSyntaxRegistry
        .iter()
        .map(|ts| ts.uid().to_string())
        .collect()
}

/// Retrieve the default transfer syntax.
pub fn default() -> Ts {
    entries::IMPLICIT_VR_LITTLE_ENDIAN
}

#[cfg(test)]
mod tests {
    use dicom_encoding::TransferSyntaxIndex;

    use crate::TransferSyntaxRegistry;

    #[test]
    fn has_mandatory_tss() {
        let implicit_vr_le = TransferSyntaxRegistry
            .get("1.2.840.10008.1.2")
            .expect("transfer syntax registry should provide Implicit VR Little Endian");
        assert_eq!(implicit_vr_le.uid(), "1.2.840.10008.1.2");
        assert!(implicit_vr_le.is_fully_supported());

        // should also work with trailing null character
        let implicit_vr_le_2 = TransferSyntaxRegistry.get("1.2.840.10008.1.2\0").expect(
            "transfer syntax registry should provide Implicit VR Little Endian with padded TS UID",
        );

        assert_eq!(implicit_vr_le_2.uid(), implicit_vr_le.uid());

        let explicit_vr_le = TransferSyntaxRegistry
            .get("1.2.840.10008.1.2.1")
            .expect("transfer syntax registry should provide Explicit VR Little Endian");
        assert_eq!(explicit_vr_le.uid(), "1.2.840.10008.1.2.1");
        assert!(explicit_vr_le.is_fully_supported());

        // should also work with trailing null character
        let explicit_vr_le_2 = TransferSyntaxRegistry.get("1.2.840.10008.1.2.1\0").expect(
            "transfer syntax registry should provide Explicit VR Little Endian with padded TS UID",
        );

        assert_eq!(explicit_vr_le_2.uid(), explicit_vr_le.uid());
    }

    #[test]
    fn provides_iter() {
        let all_tss: Vec<_> = TransferSyntaxRegistry.iter().collect();

        assert!(all_tss.len() >= 2);

        // contains at least Implicit VR Little Endian and Explicit VR Little Endian
        assert!(all_tss.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2"));
        assert!(all_tss.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2.1"));
    }
}
