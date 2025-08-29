-- Create content tags table for content categorization
CREATE TABLE content_tags (
    content_id VARCHAR(36),
    tag VARCHAR(100),
    PRIMARY KEY (content_id, tag),
    FOREIGN KEY (content_id) REFERENCES content(id) ON DELETE CASCADE
); 