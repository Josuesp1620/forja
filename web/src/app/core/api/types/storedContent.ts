/** `POST /api/v1/content`: a file stored for a binary or image field, set on it by its checksum. */
export interface StoredContent {
  checksum: string;
  name: string;
  mimetype: string;
  file_size: number;
}
