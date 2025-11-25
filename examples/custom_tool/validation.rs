//! Validation logic for the custom validation example
//!
//! This module contains all the custom validation functions and logic
//! that demonstrate different validation techniques and patterns.

use crate::models::*;

/// Extension trait providing validation methods for EmailAddress
pub trait EmailValidation {
    /// Validates the email format and domain restrictions
    ///
    /// # Returns
    /// - `Ok(())` if email is valid
    /// - `Err(String)` with descriptive error message if invalid
    fn validate(&self) -> Result<(), String>;
}

impl EmailValidation for EmailAddress {
    fn validate(&self) -> Result<(), String> {
        // Basic format validation (additional to regex pattern)
        if self.email.is_empty() {
            return Err("Email address cannot be empty".to_string());
        }

        if self.email.len() > 254 {
            return Err("Email address is too long (max 254 characters)".to_string());
        }

        // Domain restrictions for this example
        let allowed_domains = ["example.com", "test.org", "demo.net"];
        let domain = self
            .email
            .split('@')
            .nth(1)
            .ok_or("Invalid email format: missing @ symbol")?;

        if !allowed_domains.contains(&domain) {
            return Err(format!(
                "Domain '{}' is not allowed. Allowed domains: {}",
                domain,
                allowed_domains.join(", ")
            ));
        }

        // Additional format checks
        if self.email.starts_with('.') || self.email.ends_with('.') {
            return Err("Email address cannot start or end with a dot".to_string());
        }

        Ok(())
    }
}

/// Extension trait providing validation methods for PostalAddress
pub trait AddressValidation {
    /// Validates the address format and business rules
    ///
    /// # Returns
    /// - `Ok(())` if address is valid
    /// - `Err(String)` with descriptive error message if invalid
    fn validate(&self) -> Result<(), String>;
}

impl AddressValidation for PostalAddress {
    fn validate(&self) -> Result<(), String> {
        // Validate postal code format matches country
        match self.country.as_str() {
            "US" => {
                // US ZIP code validation (already handled by regex)
                if !self.postal_code.chars().all(|c| c.is_numeric() || c == '-') {
                    return Err("US postal code can only contain numbers and hyphen".to_string());
                }
            }
            "CA" => {
                // Canadian postal code format would be different
                if self.postal_code.len() != 7 || self.postal_code.chars().nth(3) != Some(' ') {
                    return Err("Canadian postal code must be in format 'A1A 1A1'".to_string());
                }
            }
            _ => {
                return Err("Only US (US) and Canada (CA) are supported".to_string());
            }
        }

        // State/country validation
        if self.country == "US" {
            // Could validate against US state list here
            let us_states = [
                "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "FL", "GA", "HI", "ID", "IL", "IN",
                "IA", "KS", "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV",
                "NH", "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN",
                "TX", "UT", "VT", "VA", "WA", "WV", "WI", "WY",
            ];

            if !us_states.contains(&self.state.as_str()) {
                return Err(format!("Invalid US state code: {}", self.state));
            }
        }

        Ok(())
    }
}

/// Extension trait providing validation methods for Priority
pub trait PriorityValidation {
    /// Validates priority based on business rules
    ///
    /// For example, Critical priority might require special authorization
    fn validate(&self, user_role: &str) -> Result<(), String>;
}

impl PriorityValidation for Priority {
    fn validate(&self, user_role: &str) -> Result<(), String> {
        match self {
            Priority::Critical => {
                if user_role != "admin" && user_role != "manager" {
                    return Err("Critical priority requires admin or manager role".to_string());
                }
            }
            Priority::High => {
                if user_role == "guest" {
                    return Err("Guest users cannot set high priority".to_string());
                }
            }
            _ => {} // No restrictions for Low/Medium
        }

        Ok(())
    }
}

/// Extension trait providing validation methods for ProductConfiguration
pub trait ProductValidation {
    /// Validates the complete product configuration
    ///
    /// This demonstrates comprehensive validation with interdependent fields.
    ///
    /// # Arguments
    /// - `user_role`: The role of the user making the request
    ///
    /// # Returns
    /// - `Ok(())` if configuration is valid
    /// - `Err(String)` with descriptive error message if invalid
    fn validate(&self, user_role: &str) -> Result<(), String>;
}

impl ProductValidation for ProductConfiguration {
    fn validate(&self, user_role: &str) -> Result<(), String> {
        // Validate product ID format (basic check)
        if self.product_id.len() != 10 || !self.product_id.starts_with("PROD-") {
            return Err("Invalid product ID format. Expected: PROD-XXXXXX".to_string());
        }

        // Validate quantity
        if self.quantity <= 0 {
            return Err("Quantity must be greater than 0".to_string());
        }

        if self.quantity > 1000 {
            return Err("Quantity cannot exceed 1000 items".to_string());
        }

        // Validate priority based on user role
        self.priority.validate(user_role)?;

        // Validate delivery address for physical products
        if self.product_id.starts_with("PROD-PHYSICAL") {
            if self.delivery_address.is_none() {
                return Err("Physical products require a delivery address".to_string());
            }

            // Validate the address itself
            if let Some(address) = &self.delivery_address {
                address.validate()?;
            }
        }

        // Validate rush delivery requirements
        if self.rush_delivery {
            if self.priority != Priority::High && self.priority != Priority::Critical {
                return Err("Rush delivery requires High or Critical priority".to_string());
            }

            // Additional business rule: rush delivery not available for certain products
            if self.product_id.contains("BULK") {
                return Err("Rush delivery not available for bulk products".to_string());
            }
        }

        // Validate special requirements
        if let Some(reqs) = &self.special_requirements {
            if reqs.contains("explosive") || reqs.contains("hazardous") {
                if self.rush_delivery {
                    return Err("Rush delivery not available for hazardous materials".to_string());
                }
            }
        }

        Ok(())
    }
}

/// Extension trait providing validation methods for OrderParameters
pub trait OrderValidation {
    /// Validates the complete order with all components
    ///
    /// # Arguments
    /// - `user_role`: The role of the user making the request
    ///
    /// # Returns
    /// - `Ok(())` if order is valid
    /// - `Err(String)` with descriptive error message if invalid
    fn validate(&self) -> Result<(), String>;
}

impl OrderValidation for OrderParameters {
    fn validate(&self) -> Result<(), String> {
        // Validate contact email
        self.contact_email.validate()?;

        // Validate billing address
        self.billing_address.validate()?;

        // Validate all products
        for (index, product) in self.products.iter().enumerate() {
            product
                .validate(&self.user_role)
                .map_err(|e| format!("Product {}: {}", index + 1, e))?;
        }

        Ok(())
    }
}
