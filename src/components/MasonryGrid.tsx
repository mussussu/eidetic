import Masonry from 'react-masonry-css';
import { useState, useEffect } from 'react';
import { ImageIcon, X, ExternalLink, Clock, Trash2 } from 'lucide-react';
import { openPath } from '@tauri-apps/plugin-opener';
import type { Screenshot } from '../types';
import {
  getImageUrl,
  formatRelativeTime,
  formatTimestamp,
  getFileName,
  truncateText,
} from '../types';

// Component to handle async image loading
function ScreenshotImage({ screenshot, onError }: { screenshot: Screenshot; onError: () => void }) {
  const [imageUrl, setImageUrl] = useState<string>('');
  const [isLoading, setIsLoading] = useState(true);

  useEffect(() => {
    const loadImage = async () => {
      const path = screenshot.thumbnail_path || screenshot.path;
      try {
        const url = await getImageUrl(path);
        setImageUrl(url);
      } catch (error) {
        console.error('[ScreenshotImage] Failed to load image:', error);
        onError();
      } finally {
        setIsLoading(false);
      }
    };

    loadImage();
  }, [screenshot.thumbnail_path, screenshot.path, onError]);

  if (isLoading) {
    return (
      <div className="w-full h-48 flex items-center justify-center bg-gray-100">
        <div className="animate-pulse text-gray-400">Loading...</div>
      </div>
    );
  }

  if (!imageUrl) {
    return (
      <div className="w-full h-48 flex items-center justify-center bg-gray-200">
        <div className="text-center">
          <ImageIcon className="w-12 h-12 text-gray-400 mx-auto mb-2" />
          <p className="text-sm text-gray-500">Image not found</p>
        </div>
      </div>
    );
  }

  return (
    <img
      src={imageUrl}
      alt={`Screenshot from ${formatTimestamp(screenshot.timestamp)}`}
      className="w-full h-auto object-cover transform group-hover:scale-105 transition-transform duration-300"
      loading="lazy"
      onError={onError}
    />
  );
}

interface MasonryGridProps {
  screenshots: Screenshot[];
  onDelete?: (id: number) => void;
}

export function MasonryGrid({ screenshots, onDelete }: MasonryGridProps) {
  const [selectedImage, setSelectedImage] = useState<Screenshot | null>(null);

  // Masonry breakpoints for responsive columns
  const breakpointColumns = {
    default: 3,
    1536: 3, // 2xl
    1280: 3, // xl
    1024: 2, // lg
    768: 2, // md
    640: 1, // sm
  };

  // Handle image load error
  const handleImageError = (_screenshotId: number, screenshot: Screenshot) => {
    console.error('[MasonryGrid] Image load error:', {
      path: screenshot.path,
      thumbnailPath: screenshot.thumbnail_path,
    });
  };

  // Open image in external viewer (system default)
  const handleOpenExternal = async (path: string) => {
    try {
      console.log('[Open] 🚀 Attempting to open:', path);
      console.log('[Open] Path exists check:', path);

      await openPath(path);

      console.log('[Open] ✅ Successfully opened:', path);
    } catch (error) {
      console.error('[Open] ❌ Failed to open:', error);
      console.error('[Open] Error type:', typeof error);
      console.error('[Open] Error details:', JSON.stringify(error, null, 2));
      alert(`Failed to open file: ${error}\n\nPath: ${path}`);
    }
  };

  // Handle delete
  const handleDelete = (id: number) => {
    if (confirm('Are you sure you want to delete this screenshot from the index?')) {
      onDelete?.(id);
      setSelectedImage(null);
    }
  };

  // Empty state
  if (screenshots.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center h-[60vh] px-4">
        <div className="inline-flex items-center justify-center w-20 h-20 rounded-full bg-gradient-to-br from-gray-400 to-gray-600 mb-6">
          <ImageIcon className="w-10 h-10 text-white" />
        </div>
        <h3 className="text-xl font-semibold text-gray-900 mb-2">
          No Screenshots Found
        </h3>
        <p className="text-gray-500 text-center max-w-md mb-6">
          Take a screenshot to get started! Screenshots from your Desktop will be
          automatically indexed.
        </p>
        <div className="inline-flex items-center gap-2 px-4 py-2 rounded-lg bg-gray-100 text-sm text-gray-600">
          <kbd className="px-2 py-1 rounded bg-white border border-gray-300 shadow-sm font-mono text-xs">
            ⌘
          </kbd>
          <kbd className="px-2 py-1 rounded bg-white border border-gray-300 shadow-sm font-mono text-xs">
            ⇧
          </kbd>
          <kbd className="px-2 py-1 rounded bg-white border border-gray-300 shadow-sm font-mono text-xs">
            4
          </kbd>
          <span className="ml-1">to take a screenshot on macOS</span>
        </div>
      </div>
    );
  }

  return (
    <>
      {/* Masonry Grid */}
      <Masonry
        breakpointCols={breakpointColumns}
        className="flex w-auto -ml-4"
        columnClassName="pl-4 bg-clip-padding"
      >
        {screenshots.map((screenshot) => {
          return (
            <div
              key={screenshot.id}
              className="mb-4 group cursor-pointer"
              onClick={() => setSelectedImage(screenshot)}
            >
              {/* Image Card */}
              <div className="relative overflow-hidden rounded-xl bg-gray-100 shadow-md hover:shadow-xl transition-all duration-300">
                {/* Image */}
                <ScreenshotImage
                  screenshot={screenshot}
                  onError={() => handleImageError(screenshot.id, screenshot)}
                />

                {/* Hover Overlay */}
                <div className="absolute inset-0 bg-gradient-to-t from-black/60 via-black/0 to-black/0 opacity-0 group-hover:opacity-100 transition-opacity duration-300">
                  <div className="absolute bottom-0 left-0 right-0 p-4">
                    <p className="text-white text-sm font-medium drop-shadow-lg">
                      {getFileName(screenshot.path)}
                    </p>
                  </div>
                </div>
              </div>

              {/* Metadata */}
              <div className="mt-2 px-1">
                <div className="flex items-center gap-1.5 text-xs text-gray-500">
                  <Clock className="w-3.5 h-3.5" />
                  <span>{formatRelativeTime(screenshot.timestamp)}</span>
                </div>

                {/* OCR Text Preview (if available) */}
                {screenshot.ocr_text &&
                  screenshot.ocr_text !== 'TODO: OCR text extraction not yet implemented' && (
                    <p className="mt-1 text-xs text-gray-400 line-clamp-2">
                      {truncateText(screenshot.ocr_text, 80)}
                    </p>
                  )}
              </div>
            </div>
          );
        })}
      </Masonry>

      {/* Full-Size Preview Modal */}
      {selectedImage && (
        <div
          className="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/80 backdrop-blur-sm"
          onClick={() => setSelectedImage(null)}
        >
          <div
            className="relative max-w-6xl max-h-[90vh] bg-white rounded-2xl shadow-2xl overflow-hidden"
            onClick={(e) => e.stopPropagation()}
          >
            {/* Header */}
            <div className="absolute top-0 left-0 right-0 bg-gradient-to-b from-black/50 to-transparent p-4 z-10">
              <div className="flex items-center justify-between">
                <div className="text-white">
                  <h3 className="font-semibold text-lg drop-shadow-lg">
                    {getFileName(selectedImage.path)}
                  </h3>
                  <p className="text-sm text-white/90 drop-shadow">
                    {formatTimestamp(selectedImage.timestamp)}
                  </p>
                </div>

                <div className="flex items-center gap-2">
                  {/* Open in file manager */}
                  <button
                    onClick={() => handleOpenExternal(selectedImage.path)}
                    className="p-2 rounded-lg bg-white/10 hover:bg-white/20 text-white backdrop-blur-sm transition-colors"
                    title="Open"
                  >
                    <ExternalLink className="w-5 h-5" />
                  </button>

                  {/* Delete */}
                  {onDelete && (
                    <button
                      onClick={() => handleDelete(selectedImage.id)}
                      className="p-2 rounded-lg bg-red-500/80 hover:bg-red-600 text-white backdrop-blur-sm transition-colors"
                      title="Delete from index"
                    >
                      <Trash2 className="w-5 h-5" />
                    </button>
                  )}

                  {/* Close */}
                  <button
                    onClick={() => setSelectedImage(null)}
                    className="p-2 rounded-lg bg-white/10 hover:bg-white/20 text-white backdrop-blur-sm transition-colors"
                    title="Close"
                  >
                    <X className="w-5 h-5" />
                  </button>
                </div>
              </div>
            </div>

            {/* Full-Size Image */}
            <ScreenshotImage
              screenshot={selectedImage}
              onError={() => {}}
            />

            {/* Footer with OCR Text */}
            {selectedImage.ocr_text &&
              selectedImage.ocr_text !==
                'TODO: OCR text extraction not yet implemented' && (
                <div className="absolute bottom-0 left-0 right-0 bg-gradient-to-t from-black/70 to-transparent p-6 z-10">
                  <div className="bg-black/30 backdrop-blur-md rounded-lg p-4">
                    <h4 className="text-white font-semibold text-sm mb-2">
                      Text Content
                    </h4>
                    <p className="text-white/90 text-sm max-h-32 overflow-y-auto">
                      {selectedImage.ocr_text}
                    </p>
                  </div>
                </div>
              )}
          </div>

          {/* Close hint */}
          <div className="absolute bottom-8 left-1/2 -translate-x-1/2 text-white/80 text-sm flex items-center gap-2">
            <kbd className="px-2 py-1 rounded bg-white/10 backdrop-blur-sm border border-white/20 shadow-sm font-mono text-xs">
              esc
            </kbd>
            <span>or click outside to close</span>
          </div>
        </div>
      )}
    </>
  );
}
