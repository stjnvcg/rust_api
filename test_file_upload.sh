#!/bin/bash

# Test script for file upload functionality
# Make sure the server is running on port 8080

echo "Testing File Management System..."
echo "=================================="

# Test 1: Upload a simple text file
echo "Test 1: Uploading a test file..."
curl -X POST http://localhost:8080/files/upload/test-user-id \
  -F "file=@test_file.txt" \
  -F "title=Test File" \
  -F "is_public=true" \
  -H "Content-Type: multipart/form-data"

echo -e "\n\nTest 1 completed."

# Test 2: Check if uploads directory was created
echo -e "\nTest 2: Checking directory structure..."
if [ -d "uploads" ]; then
    echo "✓ Uploads directory exists"
    ls -la uploads/
else
    echo "✗ Uploads directory not found"
fi

if [ -d "thumbnails" ]; then
    echo "✓ Thumbnails directory exists"
    ls -la thumbnails/
else
    echo "✗ Thumbnails directory not found"
fi

echo -e "\nTest 2 completed."

# Test 3: Test static file serving
echo -e "\nTest 3: Testing static file serving..."
if [ -f "uploads/test_file.txt" ]; then
    echo "✓ Test file exists in uploads directory"
    echo "File content:"
    cat uploads/test_file.txt
else
    echo "✗ Test file not found in uploads directory"
fi

echo -e "\nAll tests completed!" 