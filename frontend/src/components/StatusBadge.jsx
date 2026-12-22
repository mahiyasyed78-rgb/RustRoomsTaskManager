import React from 'react';

const STATUS_MAP = {
  todo: { label: 'To do', cls: 'badge-neutral' },
  in_progress: { label: 'In progress', cls: 'badge-info' },
  done: { label: 'Done', cls: 'badge-success' },
  group: { label: 'Group (Table)', cls: 'badge-warning' },
  individual: { label: 'Individual (Seat)', cls: 'badge-info' },
  admin: { label: 'Admin', cls: 'badge-primary' },
  user: { label: 'Regular User', cls: 'badge-neutral' },
};

export default function StatusBadge({ status, label }) {
  const key = String(status || '').toLowerCase();
  const cfg = STATUS_MAP[key] || { label: status || 'Unknown', cls: 'badge-neutral' };
  return <span className={`badge ${cfg.cls}`}>{label || cfg.label}</span>;
}
