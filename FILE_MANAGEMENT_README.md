# File Management System

This document describes the comprehensive file management system implemented in the Rust API, including file uploads, image/video processing, and CDN integration.

## Features

### 🚀 File Upload
- **Multipart Form Uploads**: Support for large file uploads via multipart forms
- **File Type Validation**: Automatic validation of image and video file types
- **Size Limits**: Configurable maximum file size limits
- **Unique Naming**: Automatic generation of unique filenames to prevent conflicts

### 🖼️ Image Processing
- **Automatic Thumbnails**: Generates 300x300 JPEG thumbnails for all uploaded images
- **Multiple Formats**: Supports JPEG, PNG, GIF, and WebP formats
- **Quality Optimization**: Uses Lanczos3 algorithm for high-quality resizing

### 🎥 Video Support
- **Multiple Formats**: Supports MP4, AVI, MOV, WMV, FLV, and WebM
- **Metadata Extraction**: Can extract duration and other video metadata
- **Thumbnail Generation**: Creates thumbnails from video frames (planned feature)

### 🌐 CDN Integration
- **Flexible URLs**: Configurable CDN base URLs for file serving
- **Fallback Support**: Falls back to local file serving when CDN is not configured
- **URL Generation**: Automatic generation of CDN URLs for files and thumbnails

## API Endpoints

### File Upload Endpoints

#### 1. Upload File Only
```http
POST /files/upload/{user_id}
Content-Type: multipart/form-data

file: [binary file data]
title: [optional title]
description: [optional description]
is_public: [true/false]
```

**Response:**
```json
{
  "message": "File uploaded successfully",
  "file_info": {
    "filename": "uuid-generated-name.jpg",
    "file_size": 1024000,
    "mime_type": "image/jpeg",
    "thumbnail_url": "https://cdn.com/thumb_uuid-generated-name.jpg",
    "file_url": "https://cdn.com/uuid-generated-name.jpg"
  },
  "content_id": null
}
```

#### 2. Upload File with Content Record
```http
POST /files/upload-with-content/{user_id}
Content-Type: multipart/form-data

file: [binary file data]
title: [optional title]
description: [optional description]
is_public: [true/false]
```

**Response:**
```json
{
  "message": "File uploaded and content record created successfully",
  "file_info": { ... },
  "content_id": "uuid-of-created-content"
}
```

#### 3. Batch Upload
```http
POST /files/batch-upload/{user_id}
Content-Type: multipart/form-data

files: [file1, file2, file3, ...]
```

**Response:**
```json
{
  "message": "Batch upload completed",
  "uploaded_files": [
    {
      "filename": "file1.jpg",
      "file_size": 1024000,
      "mime_type": "image/jpeg",
      "thumbnail_url": "https://cdn.com/thumb_file1.jpg",
      "file_url": "https://cdn.com/file1.jpg"
    }
  ],
  "failed_uploads": []
}
```

### File Management Endpoints

#### 4. Get File Information
```http
GET /files/{user_id}/{filename}
```

#### 5. Delete File
```http
DELETE /files/{user_id}/{filename}
```

### Static File Serving

#### 6. Serve Uploaded Files
```http
GET /static/uploads/{filename}
```

#### 7. Serve Thumbnails
```http
GET /static/thumbnails/{filename}
```

## Configuration

### Environment Variables

```bash
# File Management
UPLOAD_DIR=uploads                    # Directory for uploaded files
THUMBNAIL_DIR=thumbnails             # Directory for generated thumbnails
MAX_FILE_SIZE=104857600              # Maximum file size in bytes (100MB default)
CDN_BASE_URL=https://cdn.com         # CDN base URL (optional)

# Database
DATABASE_URL=mysql://user:pass@localhost/db
DATABASE_MAX_CONNECTIONS=5

# JWT
JWT_SECRET=your-secret-key

# Server
SERVER_PORT=8080
```

### File Type Support

#### Images
- JPEG (.jpg, .jpeg)
- PNG (.png)
- GIF (.gif)
- WebP (.webp)

#### Videos
- MP4 (.mp4)
- AVI (.avi)
- MOV (.mov)
- WMV (.wmv)
- FLV (.flv)
- WebM (.webm)

## Usage Examples

### Frontend JavaScript Example

```javascript
// Upload a single file
async function uploadFile(userId, file) {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('title', 'My Upload');
  formData.append('is_public', 'true');

  const response = await fetch(`/files/upload/${userId}`, {
    method: 'POST',
    body: formData,
    headers: {
      'Authorization': `Bearer ${token}`
    }
  });

  const result = await response.json();
  console.log('Upload successful:', result);
}

// Upload with content record
async function uploadWithContent(userId, file) {
  const formData = new FormData();
  formData.append('file', file);
  formData.append('title', 'My Content');
  formData.append('description', 'Description here');

  const response = await fetch(`/files/upload-with-content/${userId}`, {
    method: 'POST',
    body: formData,
    headers: {
      'Authorization': `Bearer ${token}`
    }
  });

  const result = await response.json();
  console.log('Content created:', result.content_id);
}
```

### cURL Examples

```bash
# Upload a file
curl -X POST http://localhost:8080/files/upload/user-uuid \
  -H "Authorization: Bearer your-jwt-token" \
  -F "file=@image.jpg" \
  -F "title=My Image" \
  -F "is_public=true"

# Upload with content
curl -X POST http://localhost:8080/files/upload-with-content/user-uuid \
  -H "Authorization: Bearer your-jwt-token" \
  -F "file=@video.mp4" \
  -F "title=My Video" \
  -F "description=Video description"

# Batch upload
curl -X POST http://localhost:8080/files/batch-upload/user-uuid \
  -H "Authorization: Bearer your-jwt-token" \
  -F "files=@image1.jpg" \
  -F "files=@image2.jpg" \
  -F "files=@video.mp4"
```

## Security Features

### Authentication & Authorization
- **JWT Required**: All file operations require valid JWT authentication
- **Role-Based Access**: Only verified performers can upload files
- **User Isolation**: Users can only access their own files

### File Validation
- **Type Checking**: Strict MIME type validation
- **Size Limits**: Configurable maximum file sizes
- **Content Scanning**: File content validation (planned feature)

### Path Traversal Protection
- **Sanitized Filenames**: Automatic filename sanitization
- **Directory Isolation**: Files are stored in isolated directories
- **Access Control**: Users cannot access files outside their scope

## Performance Optimizations

### File Processing
- **Async Operations**: All file operations are asynchronous
- **Streaming**: Large files are processed in chunks
- **Thumbnail Caching**: Generated thumbnails are cached

### Database Integration
- **Connection Pooling**: Efficient database connection management
- **Transaction Support**: Atomic operations for file and content creation
- **Indexed Queries**: Optimized database queries for file lookups

## Error Handling

### Common Error Responses

```json
// File too large
{
  "error": "File size 150000000 exceeds maximum allowed size 104857600"
}

// Invalid file type
{
  "error": "File type application/pdf is not allowed"
}

// Unauthorized
{
  "error": "User not authorized to upload files"
}

// File not found
{
  "error": "File not found or access denied"
}
```

## Deployment Considerations

### Directory Structure
```
project/
├── uploads/           # Uploaded files
├── thumbnails/        # Generated thumbnails
├── src/              # Source code
└── .env              # Environment configuration
```

### CDN Setup
1. Configure your CDN provider (CloudFront, Cloudflare, etc.)
2. Set the `CDN_BASE_URL` environment variable
3. Ensure CDN can access your upload directories
4. Configure proper CORS headers if needed

### File Cleanup
- Implement scheduled cleanup of orphaned files
- Monitor disk usage and implement alerts
- Consider implementing file lifecycle policies

## Monitoring & Logging

### Log Messages
```
INFO: File uploaded successfully by user uuid: filename.jpg
INFO: Thumbnail generated: thumb_filename.jpg
INFO: File deleted successfully by user uuid: filename.jpg
WARN: Failed to create content record: database error
ERROR: File upload failed: file size exceeded
```

### Metrics to Monitor
- Upload success/failure rates
- File processing times
- Storage usage
- CDN performance
- Error rates by type

## Future Enhancements

### Planned Features
- **Video Thumbnails**: Extract frames from videos for thumbnails
- **Image Optimization**: Automatic image compression and optimization
- **File Conversion**: Convert files to different formats
- **Virus Scanning**: Integrate antivirus scanning for uploaded files
- **Metadata Extraction**: Extract EXIF data and other metadata
- **Watermarking**: Add watermarks to images and videos
- **Cloud Storage**: Support for S3, Google Cloud Storage, etc.

### Scalability Improvements
- **Horizontal Scaling**: Support for multiple server instances
- **Load Balancing**: Distribute file processing across workers
- **Caching Layer**: Redis-based caching for file metadata
- **Queue System**: Background processing for large files

## Troubleshooting

### Common Issues

1. **File Upload Fails**
   - Check file size limits
   - Verify file type is supported
   - Ensure user has proper permissions

2. **Thumbnails Not Generated**
   - Check image format support
   - Verify thumbnail directory permissions
   - Check available disk space

3. **CDN URLs Not Working**
   - Verify CDN_BASE_URL configuration
   - Check CDN provider settings
   - Ensure files are accessible via CDN

4. **Database Errors**
   - Check database connection
   - Verify table structure
   - Check user permissions

### Debug Mode
Enable debug logging by setting:
```bash
RUST_LOG=debug,actix_web=debug
```

## Support

For issues and questions:
1. Check the logs for detailed error messages
2. Verify environment configuration
3. Test with smaller files first
4. Check file permissions and disk space 