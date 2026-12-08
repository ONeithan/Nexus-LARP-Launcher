interface ToggleSwitchProps {
  checked: boolean;
  onChange: (next: boolean) => void;
  disabled?: boolean;
  label?: string;
  description?: string;
}

export function ToggleSwitch({
  checked,
  onChange,
  disabled,
  label,
  description,
}: ToggleSwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      disabled={disabled}
      onClick={() => !disabled && onChange(!checked)}
      className={`group flex items-center justify-between gap-4 text-left w-full rounded-xl px-3 py-2.5 transition-colors ${
        disabled ? 'opacity-50 cursor-not-allowed' : 'hover:bg-white/[0.04] cursor-pointer'
      }`}
    >
      {(label || description) && (
        <div className="min-w-0">
          {label && <div className="text-sm font-medium text-[#F4F4F5]">{label}</div>}
          {description && <div className="text-xs text-[#A1A1AA] mt-0.5">{description}</div>}
        </div>
      )}
      <span
        className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full border transition-all duration-200 ${
          checked
            ? 'bg-gradient-to-r from-[#8B5CF6] to-[#6366F1] border-violet-400/50 shadow-[0_0_14px_rgba(139,92,246,0.45)]'
            : 'bg-[#191927] border-white/15'
        }`}
      >
        <span
          className={`inline-block h-4 w-4 transform rounded-full bg-white shadow transition-transform duration-200 ${
            checked ? 'translate-x-6' : 'translate-x-1'
          }`}
        />
      </span>
    </button>
  );
}
