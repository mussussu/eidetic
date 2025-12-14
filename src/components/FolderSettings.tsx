import { useState, useEffect } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { FolderPlus, Trash2, Folder, X } from 'lucide-react';
import type { WatchedFolder } from '../types';
import { formatRelativeTime } from '../types';

interface FolderSettingsProps {
  isOpen: boolean;
  onClose: () => void;
}

export function FolderSettings({ isOpen, onClose }: FolderSettingsProps) {
  const [folders, setFolders] = useState<WatchedFolder[]>([]);
  const [loading, setLoading] = useState(false);
  const [adding, setAdding] = useState(false);
  const [deletingId, setDeletingId] = useState<number | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [successMessage, setSuccessMessage] = useState<string | null>(null);

  // Load folders when modal opens
  useEffect(() => {
    if (isOpen) {
      loadFolders();
    }
  }, [isOpen]);

  // Clear messages after 5 seconds
  useEffect(() => {
    if (error || successMessage) {
      const timer = setTimeout(() => {
        setError(null);
        setSuccessMessage(null);
      }, 5000);
      return () => clearTimeout(timer);
    }
  }, [error, successMessage]);

  const loadFolders = async () => {
    try {
      setLoading(true);
      setError(null);
      console.log('[FolderSettings] Loading watched folders...');
      const data = await invoke<WatchedFolder[]>('get_watched_folders');
      console.log('[FolderSettings] Loaded folders:', data);
      setFolders(data);
    } catch (err) {
      console.error('[FolderSettings] Error loading folders:', err);
      setError(err instanceof Error ? err.message : 'Failed to load folders');
    } finally {
      setLoading(false);
    }
  };

  const addFolder = async () => {
    try {
      setAdding(true);
      setError(null);
      setSuccessMessage(null);
      console.log('[FolderSettings] Adding folder...');

      const result = await invoke<string>('add_watched_folder');
      console.log('[FolderSettings] Add folder result:', result);

      setSuccessMessage(result);

      // Refresh folder list
      await loadFolders();
    } catch (err) {
      console.error('[FolderSettings] Error adding folder:', err);
      const errorMsg = err instanceof Error ? err.message : String(err);

      // Don't show error if user just cancelled the dialog
      if (!errorMsg.includes('No folder selected')) {
        setError(errorMsg);
      }
    } finally {
      setAdding(false);
    }
  };

  const removeFolder = async (id: number, path: string) => {
    if (!confirm(`Remove folder from watch list?\n\n${path}\n\nScreenshots will remain in the database.`)) {
      return;
    }

    try {
      setDeletingId(id);
      setError(null);
      setSuccessMessage(null);
      console.log('[FolderSettings] Removing folder:', id);

      const result = await invoke<string>('remove_watched_folder', { id });
      console.log('[FolderSettings] Remove folder result:', result);

      setSuccessMessage(result);

      // Refresh folder list
      await loadFolders();
    } catch (err) {
      console.error('[FolderSettings] Error removing folder:', err);
      setError(err instanceof Error ? err.message : 'Failed to remove folder');
    } finally {
      setDeletingId(null);
    }
  };

  if (!isOpen) return null;

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-sm">
      <div className="bg-white rounded-2xl shadow-2xl w-full max-w-2xl max-h-[80vh] flex flex-col overflow-hidden">
        {/* Header */}
        <div className="flex items-center justify-between px-6 py-4 border-b border-gray-200 bg-gradient-to-r from-blue-50 to-purple-50">
          <div>
            <h2 className="text-xl font-bold text-gray-900">Watched Folders</h2>
            <p className="text-sm text-gray-600 mt-1">
              Manage folders where screenshots are automatically indexed
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-2 rounded-lg hover:bg-white/50 transition-colors"
            aria-label="Close"
          >
            <X className="w-5 h-5 text-gray-600" />
          </button>
        </div>

        {/* Messages */}
        {error && (
          <div className="mx-6 mt-4 bg-red-50 border border-red-200 rounded-lg p-3 text-sm text-red-700 flex items-start gap-2">
            <svg className="w-5 h-5 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
              <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z" clipRule="evenodd" />
            </svg>
            <span>{error}</span>
          </div>
        )}

        {successMessage && (
          <div className="mx-6 mt-4 bg-green-50 border border-green-200 rounded-lg p-3 text-sm text-green-700 flex items-start gap-2">
            <svg className="w-5 h-5 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
              <path fillRule="evenodd" d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z" clipRule="evenodd" />
            </svg>
            <span>{successMessage}</span>
          </div>
        )}

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6">
          {/* Add Folder Button */}
          <button
            onClick={addFolder}
            disabled={adding}
            className="w-full mb-6 flex items-center justify-center gap-2 px-4 py-3 bg-gradient-to-r from-blue-500 to-purple-600 text-white rounded-lg hover:from-blue-600 hover:to-purple-700 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-sm hover:shadow-md"
          >
            {adding ? (
              <>
                <div className="w-5 h-5 border-2 border-white border-t-transparent rounded-full animate-spin" />
                <span className="font-medium">Opening Folder Picker...</span>
              </>
            ) : (
              <>
                <FolderPlus className="w-5 h-5" />
                <span className="font-medium">Add Folder to Watch</span>
              </>
            )}
          </button>

          {/* Loading State */}
          {loading && folders.length === 0 && (
            <div className="space-y-3">
              {[1, 2, 3].map((i) => (
                <div
                  key={i}
                  className="bg-gray-50 rounded-lg p-4 border border-gray-200 animate-pulse"
                >
                  <div className="flex items-start justify-between">
                    <div className="flex-1">
                      <div className="h-4 bg-gray-200 rounded w-3/4 mb-2"></div>
                      <div className="h-3 bg-gray-200 rounded w-1/2"></div>
                    </div>
                    <div className="w-8 h-8 bg-gray-200 rounded"></div>
                  </div>
                </div>
              ))}
            </div>
          )}

          {/* Empty State */}
          {!loading && folders.length === 0 && (
            <div className="text-center py-12">
              <Folder className="w-16 h-16 text-gray-300 mx-auto mb-4" />
              <h3 className="text-lg font-medium text-gray-900 mb-2">No Watched Folders</h3>
              <p className="text-sm text-gray-600 max-w-sm mx-auto">
                Add folders to automatically index screenshots. New images in these folders will be detected and searchable.
              </p>
            </div>
          )}

          {/* Folders List */}
          {!loading && folders.length > 0 && (
            <div className="space-y-3">
              <p className="text-sm text-gray-600 mb-4">
                {folders.length} {folders.length === 1 ? 'folder' : 'folders'} being watched
              </p>
              {folders.map((folder) => (
                <div
                  key={folder.id}
                  className="bg-white border border-gray-200 rounded-lg p-4 hover:border-gray-300 hover:shadow-sm transition-all group"
                >
                  <div className="flex items-start justify-between gap-4">
                    <div className="flex items-start gap-3 flex-1 min-w-0">
                      {/* Folder Icon */}
                      <div className="flex-shrink-0 w-10 h-10 bg-blue-50 rounded-lg flex items-center justify-center">
                        <Folder className="w-5 h-5 text-blue-600" />
                      </div>

                      {/* Folder Info */}
                      <div className="flex-1 min-w-0">
                        <p className="font-medium text-gray-900 truncate" title={folder.path}>
                          {folder.path}
                        </p>
                        <div className="flex items-center gap-2 mt-1">
                          <span className="text-xs text-gray-500">
                            Added {formatRelativeTime(folder.added_at)}
                          </span>
                          {folder.is_active ? (
                            <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-green-50 text-green-700 border border-green-200">
                              <div className="w-1.5 h-1.5 bg-green-600 rounded-full"></div>
                              Active
                            </span>
                          ) : (
                            <span className="inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-xs font-medium bg-gray-50 text-gray-700 border border-gray-200">
                              Inactive
                            </span>
                          )}
                        </div>
                      </div>
                    </div>

                    {/* Delete Button */}
                    <button
                      onClick={() => removeFolder(folder.id, folder.path)}
                      disabled={deletingId === folder.id}
                      className="flex-shrink-0 p-2 rounded-lg hover:bg-red-50 text-gray-400 hover:text-red-600 disabled:opacity-50 disabled:cursor-not-allowed transition-colors opacity-0 group-hover:opacity-100"
                      aria-label="Remove folder"
                    >
                      {deletingId === folder.id ? (
                        <div className="w-5 h-5 border-2 border-red-600 border-t-transparent rounded-full animate-spin" />
                      ) : (
                        <Trash2 className="w-5 h-5" />
                      )}
                    </button>
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        {/* Footer */}
        <div className="px-6 py-4 border-t border-gray-200 bg-gray-50">
          <div className="flex items-center justify-between">
            <p className="text-xs text-gray-600">
              Note: Restart the app after adding/removing folders to apply changes to the file watcher.
            </p>
            <button
              onClick={onClose}
              className="px-4 py-2 bg-white border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 transition-colors font-medium"
            >
              Close
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
