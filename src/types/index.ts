// TypeScript type definitions matching Rust backend structures
import { invoke } from '@tauri-apps/api/core';

// ============================================================================
// Core Data Structures
// ============================================================================

/**
 * Screenshot metadata stored in the database
 * Matches the Rust Screenshot struct from db.rs
 */
export interface Screenshot {
  id: number;
  path: string;
  timestamp: number;
  ocr_text?: string;
  thumbnail_path?: string;
}

/**
 * Search result with similarity score
 * Matches the Rust SearchResult struct from db.rs
 */
export interface SearchResult {
  screenshot: Screenshot;
  similarity: number;
}

/**
 * Database statistics
 * Matches the Rust Stats struct from db.rs
 */
export interface Stats {
  total_screenshots: number;
  total_size_mb: number;
  oldest_date?: number;
  newest_date?: number;
}

/**
 * Watched folder metadata
 * Matches the Rust WatchedFolder struct from db.rs
 */
export interface WatchedFolder {
  id: number;
  path: string;
  added_at: number;
  is_active: boolean;
}

/**
 * Application configuration (future use)
 */
export interface AppConfig {
  watchDirectories: string[];
  modelPath: string;
  databasePath: string;
}

// ============================================================================
// Utility Functions
// ============================================================================

/**
 * Format a Unix timestamp to a human-readable date string
 *
 * @param timestamp - Unix timestamp in seconds
 * @returns Formatted date string (e.g., "Dec 11, 2025 at 3:45 PM")
 *
 * @example
 * formatTimestamp(1702310400) // "Dec 11, 2023 at 12:00 PM"
 */
export function formatTimestamp(timestamp: number): string {
  const date = new Date(timestamp * 1000); // Convert seconds to milliseconds

  const options: Intl.DateTimeFormatOptions = {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
    hour12: true,
  };

  return date.toLocaleString('en-US', options);
}

/**
 * Format a Unix timestamp to a relative time string
 *
 * @param timestamp - Unix timestamp in seconds
 * @returns Relative time string (e.g., "2 hours ago", "3 days ago")
 *
 * @example
 * formatRelativeTime(Date.now() / 1000 - 3600) // "1 hour ago"
 */
export function formatRelativeTime(timestamp: number): string {
  const now = Date.now();
  const then = timestamp * 1000;
  const diffMs = now - then;
  const diffSec = Math.floor(diffMs / 1000);
  const diffMin = Math.floor(diffSec / 60);
  const diffHour = Math.floor(diffMin / 60);
  const diffDay = Math.floor(diffHour / 24);
  const diffWeek = Math.floor(diffDay / 7);
  const diffMonth = Math.floor(diffDay / 30);
  const diffYear = Math.floor(diffDay / 365);

  if (diffSec < 60) return 'just now';
  if (diffMin < 60) return `${diffMin} ${diffMin === 1 ? 'minute' : 'minutes'} ago`;
  if (diffHour < 24) return `${diffHour} ${diffHour === 1 ? 'hour' : 'hours'} ago`;
  if (diffDay < 7) return `${diffDay} ${diffDay === 1 ? 'day' : 'days'} ago`;
  if (diffWeek < 4) return `${diffWeek} ${diffWeek === 1 ? 'week' : 'weeks'} ago`;
  if (diffMonth < 12) return `${diffMonth} ${diffMonth === 1 ? 'month' : 'months'} ago`;
  return `${diffYear} ${diffYear === 1 ? 'year' : 'years'} ago`;
}

// Cache for data URLs to avoid re-reading the same files
const imageDataUrlCache = new Map<string, Promise<string>>();

/**
 * Convert a file system path to a data URL for use in <img> tags
 *
 * This is a workaround for asset protocol issues on Linux.
 * Instead of using convertFileSrc, we read the file via a Tauri command
 * and return it as a base64 data URL.
 *
 * @param path - Absolute file system path
 * @returns Promise that resolves to a data URL
 *
 * @example
 * const url = await getImageUrl('/Users/me/Desktop/screenshot.png')
 * // Returns: 'data:image/png;base64,...'
 */
export async function getImageUrl(path: string): Promise<string> {
  if (!path) {
    console.warn('[getImageUrl] Empty path provided');
    return '';
  }

  // Check cache first
  if (imageDataUrlCache.has(path)) {
    return imageDataUrlCache.get(path)!;
  }

  // Create the promise and cache it
  const promise = (async () => {
    try {
      const dataUrl = await invoke<string>('read_image_as_data_url', { path });
      return dataUrl;
    } catch (error) {
      console.error('[getImageUrl] Error reading image:', path, error);
      return ''; // Return empty string on error to trigger fallback image
    }
  })();

  imageDataUrlCache.set(path, promise);
  return promise;
}

/**
 * Format file size in bytes to human-readable format
 *
 * @param bytes - File size in bytes
 * @returns Formatted string (e.g., "1.5 MB", "234 KB")
 *
 * @example
 * formatFileSize(1536000) // "1.46 MB"
 */
export function formatFileSize(bytes: number): string {
  const units = ['B', 'KB', 'MB', 'GB', 'TB'];
  let size = bytes;
  let unitIndex = 0;

  while (size >= 1024 && unitIndex < units.length - 1) {
    size /= 1024;
    unitIndex++;
  }

  return `${size.toFixed(2)} ${units[unitIndex]}`;
}

/**
 * Format a date range for stats display
 *
 * @param oldestDate - Unix timestamp of oldest screenshot (seconds)
 * @param newestDate - Unix timestamp of newest screenshot (seconds)
 * @returns Formatted date range string
 *
 * @example
 * formatDateRange(1672531200, 1702310400) // "Jan 1, 2023 - Dec 11, 2023"
 */
export function formatDateRange(oldestDate?: number, newestDate?: number): string {
  if (!oldestDate || !newestDate) {
    return 'No screenshots';
  }

  const oldestDateObj = new Date(oldestDate * 1000);
  const newestDateObj = new Date(newestDate * 1000);

  const formatOptions: Intl.DateTimeFormatOptions = {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
  };

  const oldest = oldestDateObj.toLocaleDateString('en-US', formatOptions);
  const newest = newestDateObj.toLocaleDateString('en-US', formatOptions);

  // If same day, only show once
  if (oldest === newest) {
    return oldest;
  }

  return `${oldest} - ${newest}`;
}

/**
 * Truncate text to a maximum length with ellipsis
 *
 * @param text - Text to truncate
 * @param maxLength - Maximum length before truncation
 * @returns Truncated text with ellipsis if needed
 *
 * @example
 * truncateText("This is a very long text", 10) // "This is a..."
 */
export function truncateText(text: string, maxLength: number): string {
  if (text.length <= maxLength) {
    return text;
  }
  return text.substring(0, maxLength) + '...';
}

/**
 * Get file name from a full path
 *
 * @param path - Full file path
 * @returns File name only
 *
 * @example
 * getFileName('/Users/me/Desktop/screenshot.png') // "screenshot.png"
 */
export function getFileName(path: string): string {
  const parts = path.split('/');
  return parts[parts.length - 1] || path;
}

/**
 * Check if a screenshot matches a search term in its OCR text
 *
 * @param screenshot - Screenshot to check
 * @param searchTerm - Search term (case-insensitive)
 * @returns True if OCR text contains the search term
 *
 * @example
 * matchesSearchTerm(screenshot, "error") // true if OCR contains "error"
 */
export function matchesSearchTerm(screenshot: Screenshot, searchTerm: string): boolean {
  if (!screenshot.ocr_text || !searchTerm) {
    return false;
  }

  return screenshot.ocr_text.toLowerCase().includes(searchTerm.toLowerCase());
}

/**
 * Sort screenshots by timestamp (newest first)
 *
 * @param screenshots - Array of screenshots
 * @returns Sorted array (does not mutate original)
 */
export function sortByNewest(screenshots: Screenshot[]): Screenshot[] {
  return [...screenshots].sort((a, b) => b.timestamp - a.timestamp);
}

/**
 * Sort screenshots by timestamp (oldest first)
 *
 * @param screenshots - Array of screenshots
 * @returns Sorted array (does not mutate original)
 */
export function sortByOldest(screenshots: Screenshot[]): Screenshot[] {
  return [...screenshots].sort((a, b) => a.timestamp - b.timestamp);
}

/**
 * Sort search results by similarity (highest first)
 *
 * @param results - Array of search results
 * @returns Sorted array (does not mutate original)
 */
export function sortBySimilarity(results: SearchResult[]): SearchResult[] {
  return [...results].sort((a, b) => b.similarity - a.similarity);
}

/**
 * Format similarity score as percentage
 *
 * @param similarity - Similarity score (0-1 range from cosine similarity)
 * @returns Formatted percentage string
 *
 * @example
 * formatSimilarity(0.8567) // "86%"
 */
export function formatSimilarity(similarity: number): string {
  return `${Math.round(similarity * 100)}%`;
}
