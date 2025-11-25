//! Service implementation for the custom validation example
//!
//! This module contains the CustomValidationService with tools demonstrating
//! various validation patterns and error handling strategies.

use rmcp::{
    ServerHandler,
    handler::server::{tool::ToolRouter, wrapper::Parameters},
    model::{CallToolResult, Content, ServerCapabilities, ServerInfo},
    tool, tool_router,
};
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::models::*;
use crate::validation::*;

/// Custom service demonstrating validation patterns
///
/// This service implements multiple tools that showcase different validation
/// techniques and error handling strategies.
#[derive(Clone)]
pub struct CustomValidationService {
    /// Track number of validation operations for demonstration
    operation_count: Arc<Mutex<i32>>,

    /// Tool router for automatic tool discovery and routing
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
}

impl CustomValidationService {
    /// Creates a new service instance
    pub fn new() -> Self {
        Self {
            operation_count: Arc::new(Mutex::new(0)),
            tool_router: Self::tool_router(),
        }
    }

    /// Helper function to increment operation counter
    pub async fn increment_operations(&self) -> i32 {
        let mut count = self.operation_count.lock().await;
        *count += 1;
        *count
    }
}

/// ============================================================================
/// TOOL IMPLEMENTATIONS
/// ============================================================================

#[tool_router]
impl CustomValidationService {
    /// Validates an email address with comprehensive checks
    ///
    /// This tool demonstrates simple validation of a single field with custom logic.
    ///
    /// # Parameters
    /// - `email`: EmailAddress struct containing the email to validate
    ///
    /// # Returns
    /// - Success message if email is valid
    /// - Detailed error message if validation fails
    #[tool(description = "Validate an email address with format and domain checking")]
    pub async fn validate_email(
        &self,
        Parameters(params): Parameters<EmailAddress>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let operation_id = self.increment_operations().await;

        // Perform custom validation
        match params.validate() {
            Ok(()) => {
                let result = serde_json::json!({
                    "valid": true,
                    "email": params.email,
                    "message": "Email address is valid",
                    "operation_id": operation_id
                });

                Ok(CallToolResult::success(vec![Content::text(
                    result.to_string(),
                )]))
            }
            Err(error) => {
                let result = serde_json::json!({
                    "valid": false,
                    "email": params.email,
                    "error": error,
                    "operation_id": operation_id
                });

                Ok(CallToolResult::error(vec![Content::text(
                    result.to_string(),
                )]))
            }
        }
    }

    /// Validates a postal address with format and business rules
    ///
    /// This tool demonstrates validation of complex structured data with
    /// interdependent fields and country-specific rules.
    ///
    /// # Parameters
    /// - `address`: PostalAddress struct containing the address to validate
    ///
    /// # Returns
    /// - Success message with normalized address if valid
    /// - Detailed error message if validation fails
    #[tool(description = "Validate a postal address with format and country-specific rules")]
    pub async fn validate_address(
        &self,
        Parameters(params): Parameters<PostalAddress>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let operation_id = self.increment_operations().await;

        // Perform address validation
        match params.validate() {
            Ok(()) => {
                let result = serde_json::json!({
                    "valid": true,
                    "address": {
                        "street": params.street,
                        "city": params.city,
                        "state": params.state,
                        "postal_code": params.postal_code,
                        "country": params.country
                    },
                    "normalized_address": format!("{}, {}, {} {}, {}",
                        params.street, params.city, params.state,
                        params.postal_code, params.country),
                    "message": "Address is valid",
                    "operation_id": operation_id
                });

                Ok(CallToolResult::success(vec![Content::text(
                    result.to_string(),
                )]))
            }
            Err(error) => {
                let result = serde_json::json!({
                    "valid": false,
                    "address": params,
                    "error": error,
                    "operation_id": operation_id
                });

                Ok(CallToolResult::error(vec![Content::text(
                    result.to_string(),
                )]))
            }
        }
    }

    /// Validates a complete order configuration with multiple products
    ///
    /// This is the most complex validation tool that demonstrates:
    /// - Multi-level validation with nested structures
    /// - Role-based access control
    /// - Business rule enforcement
    /// - Batch validation of multiple items
    ///
    /// # Parameters
    /// - `order`: OrderParameters containing the complete order configuration
    ///
    /// # Returns
    /// - Detailed validation results for all components
    /// - Error information for any validation failures
    #[tool(description = "Validate a complete order with multiple products and business rules")]
    pub async fn validate_order(
        &self,
        Parameters(params): Parameters<OrderParameters>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let operation_id = self.increment_operations().await;

        // Validate contact email
        let email_validation = params
            .contact_email
            .validate()
            .map(|_| serde_json::json!({"valid": true, "email": params.contact_email.email}))
            .map_err(|e| serde_json::json!({"valid": false, "error": e}));

        // Validate billing address
        let address_validation = params
            .billing_address
            .validate()
            .map(|_| serde_json::json!({"valid": true, "address": params.billing_address}))
            .map_err(|e| serde_json::json!({"valid": false, "error": e}));

        // Validate all products
        let mut product_validations = Vec::new();
        let mut has_invalid_product = false;

        for (index, product) in params.products.iter().enumerate() {
            match product.validate(&params.user_role) {
                Ok(()) => {
                    product_validations.push(serde_json::json!({
                        "product_index": index,
                        "product_id": product.product_id,
                        "valid": true
                    }));
                }
                Err(error) => {
                    has_invalid_product = true;
                    product_validations.push(serde_json::json!({
                        "product_index": index,
                        "product_id": product.product_id,
                        "valid": false,
                        "error": error
                    }));
                }
            }
        }

        // Overall validation result
        let email_valid = email_validation.is_ok();
        let address_valid = address_validation.is_ok();
        let products_valid = !has_invalid_product;
        let overall_valid = email_valid && address_valid && products_valid;

        let result = serde_json::json!({
            "valid": overall_valid,
            "operation_id": operation_id,
            "validation_results": {
                "contact_email": email_validation,
                "billing_address": address_validation,
                "products": product_validations
            },
            "summary": {
                "total_products": params.products.len(),
                "valid_products": params.products.len() - if has_invalid_product { 1 } else { 0 },
                "user_role": params.user_role,
                "order_notes": params.order_notes
            }
        });

        if overall_valid {
            Ok(CallToolResult::success(vec![Content::text(
                result.to_string(),
            )]))
        } else {
            Ok(CallToolResult::error(vec![Content::text(
                result.to_string(),
            )]))
        }
    }

    /// Demonstrates priority validation with role-based access control
    ///
    /// This simple tool shows how to validate enum values with business rules
    /// that depend on user permissions.
    ///
    /// # Parameters
    /// - `priority`: Priority level to validate
    /// - `user_role`: Role of the user requesting the priority
    ///
    /// # Returns
    /// - Validation result with access control information
    #[tool(description = "Validate priority based on user role and business rules")]
    pub async fn validate_priority(
        &self,
        Parameters(priority): Parameters<Priority>,
        Parameters(user_role): Parameters<String>,
    ) -> Result<CallToolResult, rmcp::ErrorData> {
        let operation_id = self.increment_operations().await;

        match priority.validate(&user_role) {
            Ok(()) => {
                let result = serde_json::json!({
                    "valid": true,
                    "priority": priority,
                    "user_role": user_role,
                    "message": format!("Priority {:?} is allowed for user role '{}'", priority, user_role),
                    "operation_id": operation_id
                });

                Ok(CallToolResult::success(vec![Content::text(
                    result.to_string(),
                )]))
            }
            Err(error) => {
                let result = serde_json::json!({
                    "valid": false,
                    "priority": priority,
                    "user_role": user_role,
                    "error": error,
                    "operation_id": operation_id
                });

                Ok(CallToolResult::error(vec![Content::text(
                    result.to_string(),
                )]))
            }
        }
    }

    /// Gets the current operation count for demonstration purposes
    ///
    /// This simple tool shows how to access shared state in a service.
    ///
    /// # Returns
    /// - Current operation counter value
    #[tool(description = "Get the current operation count from the service")]
    pub async fn get_operation_count(&self) -> Result<CallToolResult, rmcp::ErrorData> {
        let count = *self.operation_count.lock().await;

        let result = serde_json::json!({
            "operation_count": count,
            "message": "Total validation operations performed since server start"
        });

        Ok(CallToolResult::success(vec![Content::text(
            result.to_string(),
        )]))
    }
}

impl ServerHandler for CustomValidationService {
    /// Get server information
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            instructions: Some(
                "Custom validation MCP server demonstrating advanced validation patterns"
                    .to_string(),
            ),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            ..Default::default()
        }
    }
}

/// ============================================================================
/// TESTS
/// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_email_validation() {
        // Valid email
        let valid_email = EmailAddress {
            email: "test@example.com".to_string(),
        };
        assert!(valid_email.validate().is_ok());

        // Invalid domain
        let invalid_domain = EmailAddress {
            email: "test@invalid.com".to_string(),
        };
        assert!(invalid_domain.validate().is_err());

        // Empty email
        let empty_email = EmailAddress {
            email: "".to_string(),
        };
        assert!(empty_email.validate().is_err());
    }

    #[test]
    fn test_address_validation() {
        // Valid US address
        let valid_address = PostalAddress {
            street: "123 Main St".to_string(),
            city: "Anytown".to_string(),
            state: "CA".to_string(),
            postal_code: "90210".to_string(),
            country: "US".to_string(),
        };
        assert!(valid_address.validate().is_ok());

        // Invalid state
        let invalid_state = PostalAddress {
            street: "123 Main St".to_string(),
            city: "Anytown".to_string(),
            state: "XX".to_string(),
            postal_code: "90210".to_string(),
            country: "US".to_string(),
        };
        assert!(invalid_state.validate().is_err());
    }

    #[test]
    fn test_priority_validation() {
        // High priority for admin - should succeed
        assert!(Priority::High.validate("admin").is_ok());

        // High priority for guest - should fail
        assert!(Priority::High.validate("guest").is_err());

        // Medium priority for any role - should succeed
        assert!(Priority::Medium.validate("guest").is_ok());
    }

    #[test]
    fn test_product_configuration() {
        // Test digital product (no address needed)
        let valid_digital_config = ProductConfiguration {
            product_id: "PROD-00001".to_string(),
            quantity: 10,
            priority: Priority::Medium,
            delivery_address: None,
            special_requirements: None,
            rush_delivery: false,
        };

        match valid_digital_config.validate("user") {
            Ok(()) => {} // Success
            Err(e) => panic!("Digital product validation failed: {}", e),
        }

        // Test physical product (address required)
        let valid_physical_config = ProductConfiguration {
            product_id: "PROD-PHYS1".to_string(),
            quantity: 10,
            priority: Priority::Medium,
            delivery_address: Some(PostalAddress {
                street: "123 Main St".to_string(),
                city: "Anytown".to_string(),
                state: "CA".to_string(),
                postal_code: "90210".to_string(),
                country: "US".to_string(),
            }),
            special_requirements: None,
            rush_delivery: false,
        };

        match valid_physical_config.validate("user") {
            Ok(()) => {} // Success
            Err(e) => panic!("Physical product validation failed: {}", e),
        }

        // Test rush delivery without high priority
        let invalid_rush = ProductConfiguration {
            rush_delivery: true,
            priority: Priority::Low,
            ..valid_digital_config
        };
        assert!(invalid_rush.validate("user").is_err());
    }

    #[tokio::test]
    async fn test_service_creation() {
        let service = CustomValidationService::new();
        let initial_count = *service.operation_count.lock().await;
        assert_eq!(initial_count, 0);
    }

    #[tokio::test]
    async fn test_operation_counting() {
        let service = CustomValidationService::new();

        // Increment counter
        let count1 = service.increment_operations().await;
        assert_eq!(count1, 1);

        let count2 = service.increment_operations().await;
        assert_eq!(count2, 2);

        // Verify the counter is correct
        let current = *service.operation_count.lock().await;
        assert_eq!(current, 2);
    }
}
