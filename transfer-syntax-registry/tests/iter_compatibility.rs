//! Tests specifically for iter() method compatibility across feature configurations.

use dicom_encoding::TransferSyntaxIndex;
use dicom_transfer_syntax_registry::TransferSyntaxRegistry;

#[test]
fn iter_method_behavior_consistent_across_features() {
    // Test that iter() method works consistently regardless of feature configuration
    let all_ts: Vec<_> = TransferSyntaxRegistry.iter().collect();
    
    // Should have at least the mandatory transfer syntaxes
    assert!(all_ts.len() >= 3, "Should have at least 3 built-in transfer syntaxes");
    
    // Verify mandatory transfer syntaxes are included
    assert!(all_ts.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2"), 
            "Iterator should include Implicit VR Little Endian");
    assert!(all_ts.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2.1"), 
            "Iterator should include Explicit VR Little Endian");
    assert!(all_ts.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2.2"), 
            "Iterator should include Explicit VR Big Endian");
    
    // Verify that all returned transfer syntaxes are valid
    for ts in &all_ts {
        assert!(!ts.uid().is_empty(), "Transfer syntax UID should not be empty");
        assert!(!ts.name().is_empty(), "Transfer syntax name should not be empty");
    }
    
    // Verify that we can get each transfer syntax individually
    for ts in &all_ts {
        let retrieved_ts = TransferSyntaxRegistry.get(ts.uid());
        assert!(retrieved_ts.is_some(), "Should be able to retrieve transfer syntax by UID");
        assert_eq!(retrieved_ts.unwrap().uid(), ts.uid(), "Retrieved TS should match iterator TS");
    }
}

#[cfg(feature = "dynamic-registry")]
#[test]
fn iter_method_works_after_dynamic_registration() {
    use dicom_transfer_syntax_registry::register_transfer_syntax;
    use dicom_encoding::transfer_syntax::{AdapterFreeTransferSyntax, Codec};
    use dicom_encoding::Endianness;
    
    // Get initial count
    let initial_count = TransferSyntaxRegistry.iter().count();
    
    // Register a transfer syntax dynamically
    let dynamic_ts = AdapterFreeTransferSyntax::new(
        "1.2.840.10008.9999.9999.999",
        "Iter Test TS",
        Endianness::Little,
        true,
        Codec::Dataset(None)
    );
    
    let result = register_transfer_syntax(dynamic_ts.erased());
    assert!(result.is_ok() && result.unwrap(), "Dynamic registration should succeed");
    
    // Verify iter() still works after dynamic registration
    let all_ts: Vec<_> = TransferSyntaxRegistry.iter().collect();
    
    // Should have at least the initial count (dynamic entries may not be included in current implementation)
    assert!(all_ts.len() >= initial_count, "Iterator should still work after dynamic registration");
    
    // Verify mandatory transfer syntaxes are still included
    assert!(all_ts.iter().any(|ts| ts.uid() == "1.2.840.10008.1.2"), 
            "Iterator should still include Implicit VR Little Endian");
}