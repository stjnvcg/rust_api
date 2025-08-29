# Rust API - Professional Content Management Platform

[![Rust](https://img.shields.io/badge/Rust-1.89+-orange.svg)](https://www.rust-lang.org/)
[![Actix Web](https://img.shields.io/badge/Actix%20Web-4.0+-blue.svg)](https://actix.rs/)
[![SQLx](https://img.shields.io/badge/SQLx-0.7+-green.svg)](https://github.com/launchbadge/sqlx)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

A high-performance, scalable REST API built with Rust for content management, user authentication, and file handling. Designed for production use with enterprise-grade security, comprehensive file management, and role-based access control.

## 🚀 Features

### 🔐 **Authentication & Security**
- JWT-based authentication system
- Role-based access control (User/Performer roles)
- Secure password hashing with Argon2
- User verification system
- Protected API endpoints

### 👥 **User Management**
- User registration and authentication
- Performer account verification
- User profiles with customizable fields
- Role-based permissions
- Account management endpoints

### 📁 **Advanced File Management**
- **Multipart file uploads** with size validation
- **Image processing** with automatic thumbnail generation
- **Video support** for multiple formats (MP4, AVI, MOV, WMV, FLV, WebM)
- **CDN integration** with configurable base URLs
- **File type validation** and security measures
- **Batch upload** capabilities
- **Static file serving** for uploaded content

### 🎯 **Content Management**
- Content creation, reading, updating, and deletion
- Content tagging system
- Public/private content visibility
- Content metadata management
- User content organization

### 🏗️ **Architecture & Performance**
- **Async/await** throughout the codebase
- **Connection pooling** for database efficiency
- **Streaming file processing** for large uploads
- **Modular design** for easy maintenance
- **Comprehensive error handling**
- **Structured logging** with configurable levels

## 🛠️ Technology Stack

- **Backend Framework**: [Actix Web 4](https://actix.rs/) - High-performance web framework
- **Database**: MySQL with [SQLx](https://github.com/launchbadge/sqlx) for async database operations
- **Authentication**: JWT tokens with secure hashing
- **File Processing**: Image manipulation with the `image` crate
- **Configuration**: Environment-based configuration management
- **Logging**: Structured logging with `log` and `env_logger`

## 📋 Prerequisites

- **Rust** 1.89+ ([Install Rust](https://rustup.rs/))
- **MySQL** 8.0+ database server
- **Git** for version control

## 🚀 Quick Start

### 1. Clone the Repository

```bash
git clone https://github.com/goran-stojanovic/rust_api.git
cd rust_api
```

### 2. Set Up Environment Variables

```bash
cp env.example .env
```

Edit `.env` with your configuration:

```bash
# Database Configuration
DATABASE_URL=mysql://username:password@localhost:3306/rust_api
DATABASE_MAX_CONNECTIONS=5

# JWT Configuration
JWT_SECRET=your-super-secret-jwt-key-here

# Server Configuration
SERVER_PORT=8080

# File Management Configuration
UPLOAD_DIR=uploads
THUMBNAIL_DIR=thumbnails
MAX_FILE_SIZE=104857600
CDN_BASE_URL=https://your-cdn-domain.com

# Logging
RUST_LOG=info,actix_web=info
```

### 3. Set Up Database

Create the database and run the SQL scripts in the `sql/` directory:

```bash
mysql -u root -p
CREATE DATABASE rust_api;
USE rust_api;
SOURCE sql/create_users_table.sql;
SOURCE sql/create_roles_table.sql;
SOURCE sql/create_content_table.sql;
SOURCE sql/create_content_tags_table.sql;
SOURCE sql/create_verification_requests_table.sql;
SOURCE sql/seed_roles.sql;
```

### 4. Create Upload Directories

```bash
mkdir -p uploads thumbnails
```

### 5. Build and Run

```bash
# Build the project
cargo build

# Run in development mode
cargo run

# Or run in release mode
cargo run --release
```

The API will be available at `http://localhost:8080`

## 📚 API Endpoints

### 🔐 Authentication

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/auth/register` | User registration |
| `POST` | `/auth/login` | User authentication |
| `POST` | `/auth/refresh` | Refresh JWT token |

### 👥 User Management

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/users/{user_id}` | Get user profile |
| `PUT` | `/users/{user_id}` | Update user profile |
| `DELETE` | `/users/{user_id}` | Delete user account |
| `GET` | `/users/{user_id}/content` | Get user's content |

### 📁 File Management

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/files/upload/{user_id}` | Upload file only |
| `POST` | `/files/upload-with-content/{user_id}` | Upload with content record |
| `POST` | `/files/batch-upload/{user_id}` | Batch file upload |
| `GET` | `/files/{user_id}/{filename}` | Get file information |
| `DELETE` | `/files/{user_id}/{filename}` | Delete file |

### 🎯 Content Management

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/content/{user_id}` | Create content |
| `GET` | `/content/{user_id}/{content_id}` | Get content by ID |
| `PUT` | `/content/{user_id}/{content_id}` | Update content |
| `DELETE` | `/content/{user_id}/{content_id}` | Delete content |
| `POST` | `/content/{user_id}/{content_id}/tags` | Add content tags |
| `DELETE` | `/content/{user_id}/{content_id}/tags` | Remove content tags |

### 🌐 Static File Access

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/static/uploads/{filename}` | Access uploaded files |
| `GET` | `/static/thumbnails/{filename}` | Access generated thumbnails |

### 🔑 Role Management

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/roles` | Get all roles |
| `POST` | `/roles` | Create new role |
| `PUT` | `/roles/{role_id}` | Update role |
| `DELETE` | `/roles/{role_id}` | Delete role |

### ✅ Verification

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/verification/request` | Request account verification |
| `PUT` | `/verification/{request_id}/approve` | Approve verification request |
| `PUT` | `/verification/{request_id}/reject` | Reject verification request |

## 🔧 Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `DATABASE_URL` | Required | MySQL connection string |
| `DATABASE_MAX_CONNECTIONS` | `5` | Database connection pool size |
| `JWT_SECRET` | Required | Secret key for JWT tokens |
| `SERVER_PORT` | `8080` | Server listening port |
| `UPLOAD_DIR` | `uploads` | Directory for uploaded files |
| `THUMBNAIL_DIR` | `thumbnails` | Directory for generated thumbnails |
| `MAX_FILE_SIZE` | `104857600` | Maximum file size in bytes (100MB) |
| `CDN_BASE_URL` | Optional | CDN base URL for file serving |
| `RUST_LOG` | `info` | Logging level configuration |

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

## 📖 Usage Examples

### File Upload with cURL

```bash
# Upload a single file
curl -X POST http://localhost:8080/files/upload/user-uuid \
  -H "Authorization: Bearer your-jwt-token" \
  -F "file=@image.jpg" \
  -F "title=My Image" \
  -F "is_public=true"

# Upload with content record
curl -X POST http://localhost:8080/files/upload-with-content/user-uuid \
  -H "Authorization: Bearer your-jwt-token" \
  -F "file=@video.mp4" \
  -F "title=My Video" \
  -F "description=Video description"
```

### JavaScript Integration

```javascript
// Upload file with content
async function uploadFile(userId, file) {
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

### User Authentication

```javascript
// Login and get JWT token
async function login(email, password) {
  const response = await fetch('/auth/login', {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify({ email, password })
  });

  const result = await response.json();
  localStorage.setItem('token', result.token);
  return result;
}
```

## 🧪 Testing

### Run Test Script

```bash
# Make test script executable
chmod +x test_file_upload.sh

# Run file upload tests
./test_file_upload.sh
```

### Manual Testing

```bash
# Test API health
curl http://localhost:8080/

# Test authentication (replace with valid credentials)
curl -X POST http://localhost:8080/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email":"user@example.com","password":"password"}'
```

## 🏗️ Project Structure

```
rust_api/
├── src/
│   ├── auth/                 # Authentication and JWT handling
│   ├── config/               # Configuration management
│   ├── db/                   # Database connection and setup
│   ├── errors/               # Error handling and responses
│   ├── handlers/             # HTTP request handlers
│   │   ├── auth_handlers.rs  # Authentication handlers
│   │   ├── content_handlers.rs # Content management
│   │   ├── file_handlers.rs  # File upload/management
│   │   ├── user_handlers.rs  # User management
│   │   └── verification_handlers.rs # Verification system
│   ├── middleware/            # Custom middleware
│   ├── models/                # Data models and DTOs
│   ├── routes/                # API route definitions
│   ├── utils/                 # Utility functions
│   │   └── file_utils.rs     # File processing utilities
│   ├── lib.rs                 # Library entry point
│   └── main.rs               # Application entry point
├── sql/                      # Database schema and migrations
├── uploads/                  # Uploaded files storage
├── thumbnails/               # Generated thumbnails
├── tests/                    # Test files
├── Cargo.toml               # Rust dependencies
├── env.example              # Environment configuration template
├── FILE_MANAGEMENT_README.md # File management documentation
└── README.md                # This file
```

## 🚀 Deployment

### Production Considerations

1. **Environment Variables**: Set all required environment variables
2. **Database**: Use production-grade MySQL with proper indexing
3. **CDN**: Configure CDN for file serving and performance
4. **Monitoring**: Implement logging and monitoring solutions
5. **Security**: Use HTTPS and secure JWT secrets
6. **Scaling**: Consider horizontal scaling for high traffic

### Docker Deployment

```dockerfile
FROM rust:1.89 as builder
WORKDIR /usr/src/app
COPY . .
RUN cargo build --release

FROM debian:bullseye-slim
RUN apt-get update && apt-get install -y libssl1.1 ca-certificates
COPY --from=builder /usr/src/app/target/release/rust_api /usr/local/bin/rust_api
EXPOSE 8080
CMD ["rust_api"]
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🆘 Support

- **Documentation**: Check the `FILE_MANAGEMENT_README.md` for detailed file management features
- **Issues**: Report bugs and feature requests via GitHub Issues
- **Discussions**: Use GitHub Discussions for questions and community support

## 🎯 Roadmap

- [ ] Video thumbnail generation
- [ ] Image optimization and compression
- [ ] Cloud storage integration (S3, Google Cloud)
- [ ] Virus scanning for uploaded files
- [ ] Advanced search and filtering
- [ ] Real-time notifications
- [ ] API rate limiting
- [ ] GraphQL support
- [ ] WebSocket support for real-time features

---

**Built with ❤️ using Rust and Actix Web**

*For more information about the file management system, see [FILE_MANAGEMENT_README.md](FILE_MANAGEMENT_README.md)* 