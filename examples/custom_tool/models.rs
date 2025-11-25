//! Data models for the custom validation example
//!
//! This module defines all the parameter structures used in the validation examples.
//! Each model demonstrates different validation patterns and techniques.

use schemars::{JsonSchema, JsonSchema_repr};
use serde::{Deserialize, Serialize};

/// Represents a contact email with validation
///
/// This demonstrates custom validation logic that goes beyond simple type checking.
/// The validation ensures the email format is reasonable and the domain is allowed.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct EmailAddress {
    /// Email address that will be validated for format and domain
    #[schemars(regex(pattern = r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"))]
    pub email: String,
}

/// Represents a postal address with validation
///
/// This demonstrates structured validation of real-world data with multiple fields
/// that have interdependent validation rules.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct PostalAddress {
    /// Street address (required)
    pub street: String,

    /// City name (required)
    pub city: String,

    /// State or province code (2 characters, US/Canada style)
    pub state: String,

    /// Postal code with format validation
    pub postal_code: String,

    /// Country code (ISO 3166-1 alpha-2)
    pub country: String,
}

/// Priority levels for orders and processing
///
/// This demonstrates enum validation with custom business rules.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize, JsonSchema_repr)]
#[repr(i8)]
pub enum Priority {
    Low = 1,
    Medium = 2,
    High = 3,
    Critical = 4,
}

/// Product configuration with complex validation
///
/// This demonstrates how to validate complex product configurations with
/// interdependent fields and business rules.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct ProductConfiguration {
    /// Product identifier (must exist in catalog)
    pub product_id: String,

    /// Quantity with range validation
    pub quantity: i32,

    /// Priority level
    pub priority: Priority,

    /// Delivery address (required for physical products)
    pub delivery_address: Option<PostalAddress>,

    /// Special requirements (optional, limited length)
    pub special_requirements: Option<String>,

    /// Rush delivery flag (additional validation required)
    pub rush_delivery: bool,
}

/// Order parameters combining all validation scenarios
///
/// This brings together all the validation concepts into a single complex structure.
#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct OrderParameters {
    /// Customer contact email
    pub contact_email: EmailAddress,

    /// Billing address (always required)
    pub billing_address: PostalAddress,

    /// Product configurations (1-5 items)
    pub products: Vec<ProductConfiguration>,

    /// User making the request
    pub user_role: String,

    /// Order notes (optional)
    pub order_notes: Option<String>,
}
