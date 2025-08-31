#!/bin/bash

# Rust API Test Runner
# This script sets up the test environment and runs comprehensive tests

set -e

echo "🧪 Rust API Test Suite"
echo "======================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if we're in the right directory
if [ ! -f "Cargo.toml" ]; then
    print_error "Cargo.toml not found. Please run this script from the project root."
    exit 1
fi

print_status "Setting up test environment..."

# Create test directories
mkdir -p uploads thumbnails

# Set up test environment variables
export TEST_DATABASE_URL="${TEST_DATABASE_URL:-mysql://root:password@localhost:3306/rust_api_test}"
export RUST_LOG="info,actix_web=info"
export UPLOAD_DIR="uploads"
export THUMBNAIL_DIR="thumbnails"
export MAX_FILE_SIZE="1048576"
export JWT_SECRET="test-secret-key-for-testing-only"

print_status "Test database URL: $TEST_DATABASE_URL"

# Check if test database exists
print_status "Checking test database connection..."
if ! mysql -u root -p -e "USE rust_api_test;" 2>/dev/null; then
    print_warning "Test database 'rust_api_test' not found or not accessible."
    print_status "Creating test database..."
    
    # Create test database
    mysql -u root -p -e "CREATE DATABASE IF NOT EXISTS rust_api_test;" 2>/dev/null || {
        print_error "Failed to create test database. Please ensure MySQL is running and accessible."
        print_error "You can manually create the database with:"
        print_error "mysql -u root -p -e 'CREATE DATABASE rust_api_test;'"
        exit 1
    }
    
    # Run SQL scripts for test database
    print_status "Setting up test database schema..."
    for sql_file in sql/*.sql; do
        if [ -f "$sql_file" ]; then
            print_status "Running $sql_file..."
            mysql -u root -p rust_api_test < "$sql_file" 2>/dev/null || {
                print_warning "Failed to run $sql_file (this might be expected for some files)"
            }
        fi
    done
    
    print_success "Test database setup complete"
else
    print_success "Test database already exists"
fi

# Clean up any existing test data
print_status "Cleaning up test data..."
rm -rf uploads/* thumbnails/* 2>/dev/null || true

# Build the project
print_status "Building project..."
cargo build --quiet || {
    print_error "Build failed. Please fix compilation errors before running tests."
    exit 1
}

print_success "Build successful"

# Run tests
echo ""
print_status "Running test suite..."

# Run unit tests
print_status "Running unit tests..."
cargo test --lib --quiet || {
    print_error "Unit tests failed"
    exit 1
}

# Run integration tests
print_status "Running integration tests..."
cargo test --test "*" --quiet || {
    print_error "Integration tests failed"
    exit 1
}

# Run all tests with output
print_status "Running comprehensive test suite with output..."
cargo test --verbose || {
    print_error "Test suite failed"
    exit 1
}

# Clean up
print_status "Cleaning up test artifacts..."
rm -rf uploads/* thumbnails/* 2>/dev/null || true

echo ""
print_success "🎉 All tests passed successfully!"
echo ""
echo "Test Summary:"
echo "============="
echo "✅ Unit tests passed"
echo "✅ Integration tests passed"
echo "✅ Authentication tests passed"
echo "✅ User management tests passed"
echo "✅ Content management tests passed"
echo "✅ File management tests passed"
echo "✅ Error handling tests passed"
echo "✅ Concurrent request tests passed"
echo ""
echo "Your Rust API is working correctly! 🚀" 