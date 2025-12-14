import { useEffect, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { ImageIcon, Calendar, HardDrive, Sparkles } from 'lucide-react';
import type { Stats as StatsType } from '../types';
import { formatDateRange, formatFileSize } from '../types';

export function Stats() {
  const [stats, setStats] = useState<StatsType | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [reindexing, setReindexing] = useState(false);
  const [rescanning, setRescanning] = useState(false);

  // Fetch stats from backend
  const fetchStats = async () => {
    try {
      setLoading(true);
      setError(null);
      const data = await invoke<StatsType>('get_stats');
      setStats(data);
      console.log('[Stats] Fetched stats:', data);
    } catch (err) {
      console.error('[Stats] Error fetching stats:', err);
      setError(err instanceof Error ? err.message : 'Failed to load stats');
    } finally {
      setLoading(false);
    }
  };

  // Fetch stats on mount
  useEffect(() => {
    fetchStats();
  }, []);

  // Handle reindex button click
  const handleReindex = async () => {
    if (!confirm('Re-index all screenshots with AI embeddings? This may take several minutes.')) {
      return;
    }

    setReindexing(true);
    try {
      console.log('[Stats] Starting re-index...');
      const result = await invoke<string>('reindex_with_clip');
      console.log('[Stats] Reindex result:', result);
      alert(result);
      // Refresh stats after reindexing
      await fetchStats();
    } catch (err) {
      console.error('[Stats] Reindex failed:', err);
      alert('Reindex failed: ' + (err instanceof Error ? err.message : String(err)));
    } finally {
      setReindexing(false);
    }
  };

  // Handle rescan all folders button click
  const handleRescan = async () => {
    if (!confirm('Rescan all watched folders for new screenshots? This will index any screenshots not yet in the database.')) {
      return;
    }

    setRescanning(true);
    try {
      console.log('[Stats] Starting folder rescan...');
      const count = await invoke<number>('index_existing_screenshots');
      console.log('[Stats] Rescan result:', count);
      alert(`✅ Scanned folders and found ${count} new screenshots to index`);
      // Refresh stats after rescanning
      await fetchStats();
    } catch (err) {
      console.error('[Stats] Rescan failed:', err);
      alert('Rescan failed: ' + (err instanceof Error ? err.message : String(err)));
    } finally {
      setRescanning(false);
    }
  };

  // Listen for new screenshots being indexed
  useEffect(() => {
    const unlisten = listen('screenshot-indexed', () => {
      console.log('[Stats] Screenshot indexed, refreshing stats...');
      fetchStats();
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Loading state
  if (loading && !stats) {
    return (
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {[1, 2, 3].map((i) => (
          <div
            key={i}
            className="bg-white rounded-xl p-6 shadow-sm border border-gray-200 animate-pulse"
          >
            <div className="flex items-start justify-between">
              <div className="flex-1">
                <div className="h-4 bg-gray-200 rounded w-20 mb-3"></div>
                <div className="h-8 bg-gray-200 rounded w-16"></div>
              </div>
              <div className="w-10 h-10 bg-gray-200 rounded-lg"></div>
            </div>
          </div>
        ))}
      </div>
    );
  }

  // Error state
  if (error) {
    return (
      <div className="bg-red-50 border border-red-200 rounded-xl p-4 text-sm text-red-700">
        <strong>Error loading stats:</strong> {error}
      </div>
    );
  }

  // No stats yet
  if (!stats) {
    return null;
  }

  const totalSizeMB = stats.total_size_mb;
  const dateRange = formatDateRange(stats.oldest_date, stats.newest_date);

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {/* Total Screenshots */}
        <StatCard
          icon={<ImageIcon className="w-5 h-5" />}
          label="Screenshots"
          value={stats.total_screenshots.toLocaleString()}
          iconColor="text-blue-600"
          iconBg="bg-blue-50"
        />

        {/* Date Range */}
        <StatCard
          icon={<Calendar className="w-5 h-5" />}
          label="Date Range"
          value={dateRange}
          iconColor="text-purple-600"
          iconBg="bg-purple-50"
          valueSize="text-sm"
        />

        {/* Storage Size */}
        <StatCard
          icon={<HardDrive className="w-5 h-5" />}
          label="Total Size"
          value={formatFileSize(totalSizeMB * 1024 * 1024)} // Convert MB back to bytes for formatting
          iconColor="text-green-600"
          iconBg="bg-green-50"
        />
      </div>

      {/* Action Buttons */}
      <div className="flex justify-end gap-3">
        {/* Rescan Folders Button */}
        <button
          onClick={handleRescan}
          disabled={rescanning}
          className="inline-flex items-center gap-2 px-4 py-2 bg-white border border-gray-300 text-gray-700 rounded-lg hover:bg-gray-50 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-sm hover:shadow-md"
        >
          {rescanning ? (
            <>
              <div className="w-4 h-4 border-2 border-gray-700 border-t-transparent rounded-full animate-spin" />
              <span>Scanning Folders...</span>
            </>
          ) : (
            <>
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
              </svg>
              <span>Rescan Folders</span>
            </>
          )}
        </button>

        {/* AI Reindex Button */}
        <button
          onClick={handleReindex}
          disabled={reindexing}
          className="inline-flex items-center gap-2 px-4 py-2 bg-gradient-to-r from-blue-500 to-purple-600 text-white rounded-lg hover:from-blue-600 hover:to-purple-700 disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-sm hover:shadow-md"
        >
          {reindexing ? (
            <>
              <div className="w-4 h-4 border-2 border-white border-t-transparent rounded-full animate-spin" />
              <span>Generating AI Embeddings...</span>
            </>
          ) : (
            <>
              <Sparkles className="w-4 h-4" />
              <span>Generate AI Embeddings</span>
            </>
          )}
        </button>
      </div>
    </div>
  );
}

interface StatCardProps {
  icon: React.ReactNode;
  label: string;
  value: string | number;
  iconColor: string;
  iconBg: string;
  valueSize?: string;
}

function StatCard({
  icon,
  label,
  value,
  iconColor,
  iconBg,
  valueSize = 'text-3xl',
}: StatCardProps) {
  return (
    <div className="bg-white rounded-xl p-6 shadow-sm border border-gray-200 hover:shadow-md transition-shadow">
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <p className="text-sm font-medium text-gray-600 mb-2">{label}</p>
          <p className={`${valueSize} font-bold text-gray-900`}>{value}</p>
        </div>
        <div className={`${iconBg} ${iconColor} p-3 rounded-lg`}>{icon}</div>
      </div>
    </div>
  );
}
