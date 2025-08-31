# Testing Guide for Rust API

This guide covers the comprehensive testing suite for the Rust API, including unit tests, integration tests, and end-to-end testing.

## 🧪 Test Overview

The testing suite includes:

- **Authentication Tests**: User registration, login, token validation
- **User Management Tests**: Profile operations, user content access
- **Content Management Tests**: CRUD operations, content tagging
- **File Management Tests**: File uploads, processing, file operations
- **Integration Tests**: Full workflow testing, error handling, concurrent requests

## 🚀 Quick Start

### Run All Tests

```bash
./run_tests.sh
```

This script will:
1. Set up the test environment
2. Create test database if needed
3. Run all tests
4. Clean up test artifacts

### Run Tests Manually

```bash
# Run all tests
cargo test

# Run specific test modules
cargo test auth_tests
cargo test user_tests
cargo test content_tests
cargo test file_tests

# Run with verbose output
cargo test --verbose

# Run specific test
cargo test test_user_registration
```

## 📋 Test Environment Setup

### Prerequisites

- **MySQL** running and accessible
- **Rust** 1.89+ installed
- **Git** for version control

### Environment Variables

The test runner automatically sets these environment variables:

```bash
TEST_DATABASE_URL=mysql://root:password@localhost:3306/rust_api_test
RUST_LOG=info,actix_web=info
UPLOAD_DIR=uploads
THUMBNAIL_DIR=thumbnails
MAX_FILE_SIZE=1048576
JWT_SECRET=test-secret-key-for-testing-only
```

### Test Database Setup

The test runner will automatically:
1. Create `rust_api_test` database if it doesn't exist
2. Run SQL scripts to set up schema
3. Clean up after tests complete

## 📚 Test Categories

### 1. Authentication Tests (`tests/auth_tests.rs`)

Tests user registration and authentication:

- ✅ **User Registration**: Test user account creation
- ✅ **Performer Registration**: Test performer account creation
- ✅ **User Login**: Test successful authentication
- ✅ **Invalid Login**: Test failed authentication
- ✅ **Duplicate Email**: Test duplicate registration prevention

**Example Test:**
```rust
#[actix_web::test]
async fn test_user_registration() {
    let app = create_test_app().await;
    
    let user_data = serde_json::json!({
        "username": "newuser",
        "email": "newuser@example.com",
        "password": "password123",
        "user_type": "user"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
}
```

### 2. User Management Tests (`tests/user_tests.rs`)

Tests user profile operations:

- ✅ **Get User Profile**: Retrieve user information
- ✅ **Update User Profile**: Modify user data
- ✅ **Get User Content**: List user's content
- ✅ **Unauthorized Access**: Test access control
- ✅ **Delete User Account**: Test account deletion
- ✅ **Invalid User ID**: Test error handling

### 3. Content Management Tests (`tests/content_tests.rs`)

Tests content CRUD operations:

- ✅ **Create Content**: Test content creation
- ✅ **Get Content**: Retrieve content by ID
- ✅ **Update Content**: Modify content data
- ✅ **Delete Content**: Remove content
- ✅ **Add Content Tags**: Test tagging system
- ✅ **Remove Content Tags**: Test tag removal
- ✅ **Unauthorized Access**: Test content access control
- ✅ **Non-Performer Creation**: Test role restrictions

### 4. File Management Tests (`tests/file_tests.rs`)

Tests file upload and management:

- ✅ **File Upload**: Test file upload endpoint
- ✅ **Upload with Content**: Test content creation with file
- ✅ **Get File Info**: Retrieve file metadata
- ✅ **Delete File**: Remove files
- ✅ **Unauthorized Access**: Test file access control
- ✅ **Static File Serving**: Test file access endpoints
- ✅ **Thumbnail Serving**: Test thumbnail access
- ✅ **Non-Performer Upload**: Test role restrictions
- ✅ **Batch Upload**: Test multiple file uploads

### 5. Integration Tests (`tests/integration_tests.rs`)

Tests complete workflows:

- ✅ **Full User Workflow**: Complete user journey
- ✅ **Error Handling**: Test error responses
- ✅ **Concurrent Requests**: Test system under load

## 🔧 Test Utilities

### Common Test Functions

The test suite includes helper functions for common operations:

```rust
// Create test application
async fn create_test_app() -> impl actix_web::dev::Service<...>

// Create test user and get token
async fn create_test_user(app: &...) -> (Uuid, String)

// Create test performer and get token
async fn create_test_performer(app: &...) -> (Uuid, String)

// Create test content
async fn create_test_content(app: &..., user_id: &Uuid, token: &str) -> Uuid
```

### Test Data

Standard test data is used across all tests:

```rust
// User data
let user_data = serde_json::json!({
    "username": "testuser",
    "email": "test@example.com",
    "password": "testpassword123",
    "user_type": "user"
});

// Content data
let content_data = serde_json::json!({
    "content_type": "image",
    "title": "Test Content",
    "description": "Test description",
    "file_url": "test_file.jpg",
    "file_size": 1024,
    "is_public": true
});
```

## 🐛 Debugging Tests

### Common Issues

1. **Database Connection Failed**
   ```bash
   # Check MySQL is running
   sudo systemctl status mysql
   
   # Create test database manually
   mysql -u root -p -e "CREATE DATABASE rust_api_test;"
   ```

2. **Test Database Schema Issues**
   ```bash
   # Reset test database
   mysql -u root -p -e "DROP DATABASE rust_api_test; CREATE DATABASE rust_api_test;"
   ./run_tests.sh
   ```

3. **File Permission Issues**
   ```bash
   # Fix upload directory permissions
   chmod 755 uploads thumbnails
   ```

### Running Individual Tests

```bash
# Run specific test
cargo test test_user_registration -- --nocapture

# Run tests with output
cargo test -- --nocapture

# Run tests in parallel
cargo test -- --test-threads=1
```

### Test Logging

Enable detailed logging for debugging:

```bash
export RUST_LOG=debug,actix_web=debug
cargo test --verbose
```

## 📊 Test Coverage

The test suite covers:

- **API Endpoints**: All major endpoints tested
- **Authentication**: JWT token validation
- **Authorization**: Role-based access control
- **Error Handling**: Invalid requests and edge cases
- **Data Validation**: Input validation and sanitization
- **File Operations**: Upload, processing, and serving
- **Database Operations**: CRUD operations and transactions
- **Concurrent Access**: Multiple simultaneous requests

## 🚀 Continuous Integration

### GitHub Actions

Add this to `.github/workflows/tests.yml`:

```yaml
name: Tests

on: [push, pull_request]

jobs:
  test:
    runs-on: ubuntu-latest
    
    services:
      mysql:
        image: mysql:8.0
        env:
          MYSQL_ROOT_PASSWORD: password
          MYSQL_DATABASE: rust_api_test
        ports:
          - 3306:3306
        options: --health-cmd="mysqladmin ping" --health-interval=10s --health-timeout=5s --health-retries=3

    steps:
    - uses: actions/checkout@v2
    
    - name: Install Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
    
    - name: Run tests
      run: |
        export TEST_DATABASE_URL="mysql://root:password@localhost:3306/rust_api_test"
        export JWT_SECRET="test-secret-key"
        cargo test --verbose
```

## 📈 Performance Testing

### Load Testing

For performance testing, consider using tools like:

- **Apache Bench (ab)**: Simple load testing
- **wrk**: High-performance HTTP benchmarking
- **Artillery**: Node.js-based load testing

Example load test:
```bash
# Install wrk
brew install wrk

# Run load test
wrk -t12 -c400 -d30s http://localhost:8080/
```

## 🔍 Test Best Practices

1. **Isolation**: Each test should be independent
2. **Cleanup**: Always clean up test data
3. **Realistic Data**: Use realistic test data
4. **Error Cases**: Test both success and failure scenarios
5. **Performance**: Monitor test execution time
6. **Documentation**: Document complex test scenarios

## 📝 Adding New Tests

### Test Structure

```rust
#[actix_web::test]
async fn test_new_feature() {
    // Arrange
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    // Act
    let req = test::TestRequest::post()
        .uri("/new-endpoint")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&test_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    // Assert
    assert!(resp.status().is_success());
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["expected_field"] == "expected_value");
}
```

### Test Naming Convention

- `test_<feature>_<action>`: e.g., `test_user_registration`
- `test_<feature>_<error_case>`: e.g., `test_invalid_login`
- `test_<feature>_<edge_case>`: e.g., `test_concurrent_requests`

## 🎯 Test Results

When all tests pass, you'll see:

```
🎉 All tests passed successfully!

Test Summary:
=============
✅ Unit tests passed
✅ Integration tests passed
✅ Authentication tests passed
✅ User management tests passed
✅ Content management tests passed
✅ File management tests passed
✅ Error handling tests passed
✅ Concurrent request tests passed

Your Rust API is working correctly! 🚀
```

This comprehensive testing suite ensures your API is robust, secure, and ready for production use! 