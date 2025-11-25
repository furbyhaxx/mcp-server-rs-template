# Implementation Plan: cargo-generate compatibility

## Key Data
- **Goal**: Transform the Rust MCP server starter template into a cargo-generate compatible template that users can generate with custom project names, configurations, and metadata
- **Vision**: Create a reusable template that accelerates MCP server development by providing a production-ready foundation that can be customized during generation

### Must Have's
- Convert Cargo.toml to Cargo.toml.liquid with template variables
- Replace all hardcoded project references with liquid template variables
- Create .cargo-generate.toml configuration file defining template variables
- Ensure all generated projects are immediately compilable and functional
- Update documentation to reflect template usage and customization options
- Conditional feature selection during generation
- Customizable tool implementations
- Multiple transport options with conditional compilation
- Template examples and documentation
- Integration with cargo-generate best practices

### Nice To Have's
- Advanced conditional compilation patterns
- Custom post-generation scripts for project setup
- Integration with external development tools

### Must Not Have's
- Any hardcoded project names or paths in generated files
- Broken references after template substitution
- Loss of existing functionality during templating
- Dependencies on non-existent template variables

### Constraints
- Must maintain compatibility with cargo-generate's Liquid templating syntax
- Cannot change the core architecture or functionality
- All template variables must have sensible defaults
- Generated projects must be ready-to-use without manual fixes

## Success Criteria
- [ ] Template variables defined in .cargo-generate.toml
- [ ] All hardcoded references replaced with liquid variables
- [ ] Cargo.toml.liquid creates valid Cargo.toml after generation
- [ ] Generated projects compile and run successfully
- [ ] Documentation updated for template usage
- [ ] No broken references or missing substitutions
- [ ] Template follows cargo-generate best practices

## Implementation Plan

### Phase 1: Template Configuration and Variables
- [ ] Create .cargo-generate.toml with comprehensive variable definitions
- [ ] Define template variables for project metadata (name, author, description, etc.)
- [ ] Set up conditional feature selection (transport types, tools, etc.)
- [ ] Configure customizable tool implementation options
- [ ] Set up template hooks and post-generation scripts
- [ ] Define conditional compilation patterns for different project types

### Phase 2: Core Files Templating
- [ ] Convert Cargo.toml to Cargo.toml.liquid with comprehensive variables
- [ ] Set up conditional dependencies and feature flags in Cargo.toml.liquid
- [ ] Create conditional compilation patterns for source files
- [ ] Configure multiple transport options with conditional compilation
- [ ] Set up customizable tool implementation templates

### Phase 3: Source Code Variable Substitution
- [ ] Replace all hardcoded project names in source files
- [ ] Update service configuration with template variables
- [ ] Replace author and repository references throughout codebase
- [ ] Update configuration files with template variables
- [ ] Create conditional tool implementation patterns
- [ ] Set up transport-specific conditional code

### Phase 4: Template Examples and Documentation
- [ ] Create template examples for different use cases
- [ ] Document conditional feature usage patterns
- [ ] Create examples for different transport configurations
- [ ] Add examples for custom tool implementations
- [ ] Document all available template variables and options

### Phase 5: Testing and Verification
- [ ] Test template generation with all variable combinations
- [ ] Verify conditional features work correctly
- [ ] Test all transport options and configurations
- [ ] Verify generated projects compile and run on different platforms
- [ ] Test customizable tool implementations
- [ ] Validate documentation examples work with generated projects
- [ ] Test template hooks and post-generation scripts

### Phase 6: Documentation Updates
- [ ] Update README.md for comprehensive template usage
- [ ] Add detailed cargo-generate usage examples
- [ ] Document all available template variables and conditionals
- [ ] Create getting started guide for generated projects
- [ ] Add troubleshooting guide for common template issues

## Testing Checklist
- [ ] Template generation with default variables
- [ ] Template generation with custom project name
- [ ] Template generation with custom author info
- [ ] Generated project compiles without errors
- [ ] Generated project runs with stdio transport
- [ ] All MCP tools work in generated project
- [ ] Configuration system works in generated project
- [ ] Documentation examples are accurate

## Notes
- cargo-generate uses Liquid templating syntax with {{ variable }} format
- Template variables should have sensible defaults for immediate usability
- All relative paths and imports must remain valid after substitution
- Consider conditional features for optional components