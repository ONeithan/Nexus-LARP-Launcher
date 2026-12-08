interface ChoiceOption {
  value: string;
  label: string;
  hint?: string;
}

interface ChoiceButtonsProps {
  options: ChoiceOption[];
  value: string;
  onChange: (value: string) => void;
  disabled?: boolean;
  compact?: boolean;
}

export function ChoiceButtons({
  options,
  value,
  onChange,
  disabled,
  compact,
}: ChoiceButtonsProps) {
  return (
    <div className="flex flex-wrap gap-1.5">
      {options.map((opt) => {
        const active = opt.value === value;
        return (
          <button
            key={opt.value}
            type="button"
            disabled={disabled}
            onClick={() => onChange(opt.value)}
            title={opt.hint}
            className={`rounded-xl border font-medium transition-all duration-150 text-left ${
              compact ? 'px-3 py-1.5 text-xs' : 'px-3.5 py-2 text-sm'
            } ${
              active
                ? 'bg-[#8B5CF6]/20 border-[#8B5CF6] text-white shadow-[0_0_14px_rgba(139,92,246,0.22)]'
                : 'bg-[#0c0c14] border-white/10 text-[#A1A1AA] hover:text-white hover:border-white/25'
            } disabled:opacity-50`}
          >
            {opt.label}
          </button>
        );
      })}
    </div>
  );
}
