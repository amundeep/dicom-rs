//! Error types for dynamic transfer syntax registration.

use std::fmt;

/// Errors that can occur during transfer syntax registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistrationError {
    /// The dynamic transfer syntax registry feature is not enabled.
    /// 
    /// This error occurs when attempting to register a transfer syntax at runtime
    /// without enabling the "dynamic-registry" Cargo feature.
    FeatureNotEnabled,
    
    /// A threading error occurred while accessing the registry.
    /// 
    /// This error occurs when the RwLock protecting the dynamic registry
    /// becomes poisoned due to a panic in another thread.
    ThreadingError,
}

impl fmt::Display for RegistrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistrationError::FeatureNotEnabled => {
                write!(f, "Dynamic transfer syntax registration is not enabled. Enable the 'dynamic-registry' Cargo feature to use this functionality.")
            }
            RegistrationError::ThreadingError => {
                write!(f, "Threading error occurred while accessing the transfer syntax registry. The registry lock may be poisoned.")
            }
        }
    }
}

impl std::error::Error for RegistrationError {}

/// Helper functions for error conversion and handling.
impl RegistrationError {
    /// Create a FeatureNotEnabled error with additional context.
    pub fn feature_not_enabled() -> Self {
        RegistrationError::FeatureNotEnabled
    }
    
    /// Create a ThreadingError with additional context.
    pub fn threading_error() -> Self {
        RegistrationError::ThreadingError
    }
    
    /// Check if this error indicates the feature is not enabled.
    pub fn is_feature_not_enabled(&self) -> bool {
        matches!(self, RegistrationError::FeatureNotEnabled)
    }
    
    /// Check if this error indicates a threading problem.
    pub fn is_threading_error(&self) -> bool {
        matches!(self, RegistrationError::ThreadingError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registration_error_display() {
        let feature_error = RegistrationError::FeatureNotEnabled;
        assert!(feature_error.to_string().contains("dynamic-registry"));
        
        let threading_error = RegistrationError::ThreadingError;
        assert!(threading_error.to_string().contains("Threading error"));
    }
    
    #[test]
    fn test_registration_error_helpers() {
        let feature_error = RegistrationError::feature_not_enabled();
        assert!(feature_error.is_feature_not_enabled());
        assert!(!feature_error.is_threading_error());
        
        let threading_error = RegistrationError::threading_error();
        assert!(threading_error.is_threading_error());
        assert!(!threading_error.is_feature_not_enabled());
    }
    
    #[test]
    fn test_registration_error_equality() {
        assert_eq!(RegistrationError::FeatureNotEnabled, RegistrationError::FeatureNotEnabled);
        assert_eq!(RegistrationError::ThreadingError, RegistrationError::ThreadingError);
        assert_ne!(RegistrationError::FeatureNotEnabled, RegistrationError::ThreadingError);
    }
    
    #[test]
    fn test_registration_error_debug() {
        let feature_error = RegistrationError::FeatureNotEnabled;
        let debug_str = format!("{:?}", feature_error);
        assert!(debug_str.contains("FeatureNotEnabled"));
        
        let threading_error = RegistrationError::ThreadingError;
        let debug_str = format!("{:?}", threading_error);
        assert!(debug_str.contains("ThreadingError"));
    }
}