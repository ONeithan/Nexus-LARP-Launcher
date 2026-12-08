interface SegmentedOption {
  value: string;
  label: string;
  badge?: string;
}

interface SegmentedControlProps {
  options: SegmentedOption[];
  value: string;
  onChange: (value: string) => void;
  disabled?: boolean;
  size?: 'sm' | 'md';
}

export function SegmentedControl({
  options,
  value,
  onChange,
  disabled,
  size = 'md',
}: SegmentedControlProps) {
  return (
    <div
      className={`inline-flex flex-wrap gap-1 rounded-xl bg-[#09090F] p-1 border border-white/10 ${
        disabled ? 'opacity-50 pointer-events-none' : ''
      }`}
    >
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            disabled={disabled}
            onClick={() => onChange(opt.value)}
            className={`rounded-lg font-medium transition-all duration-150 flex items-center gap-1.5 ${
              size === 'sm' ? 'px-2.5 py-1 text-xs' : 'px-3.5 py-1.5 text-sm'
            } ${
              active
                ? 'bg-gradient-to-r from-[#8B5CF6] to-[#6366F1] text-white shadow-[0_2px_12px_rgba(139,92,246,0.38)]'
                : 'text-[#A1A1AA] hover:text-white hover:bg-white/[0.05]'
            }`}
          >
            <span>{opt.label}</span>
            {opt.badge && (
              <span
                className={`text-[10px] px-1.5 py-0.2 rounded ${
                  active ? 'bg-white/20 text-white' : 'bg-white/5 text-[#A1A1AA]'
                }`}
              >
                {opt.badge}
              </span>
            )}
          </button>
        );
      })}
    </div>
  );
}
