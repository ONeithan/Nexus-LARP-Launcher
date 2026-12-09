interface StatusBadgeProps {
  tone: 'success' | 'warning' | 'error' | 'info' | 'purple' | 'neutral';
  children: React.ReactNode;
  className?: string;
}

const TONES: Record<StatusBadgeProps['tone'], string> = {
  success: 'bg-[#34D399]/15 text-[#34D399] border-[#34D399]/35',
  warning: 'bg-[#FBBF24]/15 text-[#FBBF24] border-[#FBBF24]/35',
  error: 'bg-[#F87171]/15 text-[#F87171] border-[#F87171]/35',
  info: 'bg-[#6366F1]/15 text-indigo-300 border-[#6366F1]/35',
  purple: 'bg-[#8B5CF6]/15 text-[#A78BFA] border-[#8B5CF6]/35',
  neutral: 'bg-white/5 text-[#A1A1AA] border-white/10',
};

export function StatusBadge({ tone, children, className = '' }: StatusBadgeProps) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 whitespace-nowrap shrink-0 text-xs font-medium px-2.5 py-0.5 rounded-full border ${TONES[tone]} ${className}`}
    >
      {children}
    </span>
  );
}
