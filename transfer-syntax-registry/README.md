# DICOM-rs `transfer-syntax-registry`

[![CratesIO](https://img.shields.io/crates/v/dicom-transfer-syntax-registry.svg)](https://crates.io/crates/dicom-transfer-syntax-registry)
[![Documentation](https://docs.rs/dicom-transfer-syntax-registry/badge.svg)](https://docs.rs/dicom-transfer-syntax-registry)

This sub-project implements a registry of DICOM transfer syntaxes,
which can be optionally extended through multiple mechanisms.

## Features

### Static Registry (Default)

By default, the registry provides a fixed set of built-in transfer syntaxes
that cover the basic DICOM level of conformance plus support for some
transfer syntaxes with compressed pixel data.

### Compile-Time Extension (`inventory-registry`)

An implementation based on [`inventory`] can be used through the Cargo feature
`inventory-registry`. `inventory` allows for users to register new transfer
syntax implementations in a compile time plugin-like fashion,
but not all environments support it (such as WebAssembly).

### Runtime Registration (`dynamic-registry`)

When the `dynamic-registry` Cargo feature is enabled, the registry supports
runtime registration of transfer syntaxes. This allows applications to add
support for unknown or proprietary transfer syntaxes encountered at runtime.

```rust
use dicom_transfer_syntax_registry::register_transfer_syntax;
use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
use dicom_encoding::Endianness;

// Create and register a custom transfer syntax
let custom_ts = AdapterFreeTransferSyntax::new(
    "1.2.3.4.5.6.7.8.9.0",
    "Custom Transfer Syntax",
    Endianness::Little,
    true,
    Codec::Dataset(None)
);

match register_transfer_syntax(custom_ts.erased()) {
    Ok(true) => println!("Transfer syntax registered successfully"),
    Ok(false) => println!("Transfer syntax not registered due to replacement rules"),
    Err(e) => eprintln!("Registration failed: {}", e),
}
```

#### When to Use Dynamic Registration

Dynamic registration is particularly useful for:

- **Unknown Transfer Syntaxes**: Handling DICOM files with transfer syntaxes not known at compile time
- **Plugin Architectures**: Systems where transfer syntax support can be extended through runtime modules
- **Legacy System Integration**: Dealing with older or non-standard DICOM implementations
- **Research and Development**: Experimenting with new compression algorithms or transfer syntax variations

The dynamic registry is fully thread-safe and maintains backward compatibility with existing code.
When the feature is disabled, there is zero performance overhead compared to the static registry.

## Transfer Syntax Support

The registry supports various transfer syntaxes through different Cargo features:

| Feature | Description | Transfer Syntaxes |
|---------|-------------|-------------------|
| (default) | Built-in uncompressed transfer syntaxes | Implicit VR LE, Explicit VR LE, Explicit VR BE |
| `inventory-registry` | Compile-time plugin registration | Enables third-party transfer syntax registration |
| `dynamic-registry` | Runtime registration | Enables runtime transfer syntax registration |
| `deflate` | Deflated transfer syntax support | Deflated Explicit VR LE, JPIP Referenced Deflate |
| `native` | Native Rust implementations | JPEG Baseline, RLE Lossless |
| `jpeg` | JPEG support | JPEG Baseline, Extended, Lossless variants |
| `jpegxl` | JPEG XL support | JPEG XL Lossless, JPEG XL, JPEG XL Recompression |
| `charls` | JPEG-LS support via CharLS | JPEG-LS Lossless, JPEG-LS Lossy |
| `openjp2` | JPEG 2000 via Rust port | JPEG 2000 variants, High-Throughput JPEG 2000 |
| `openjpeg-sys` | JPEG 2000 via native bindings | JPEG 2000 variants (conflicts with `openjp2`) |
| `rle` | RLE Lossless support | RLE Lossless |

[`inventory`]: https://crates.io/crates/inventory
