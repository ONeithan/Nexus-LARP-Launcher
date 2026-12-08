interface RangeSliderProps {
  value: number;
  min: number;
  max: number;
  step?: number;
  unit?: string;
  onChange: (val: number) => void;
  disabled?: boolean;
  marks?: { value: number; label: string }[];
}

export function RangeSlider({
  value,
  min,
  max,
  step = 1,
  unit = '',
  onChange,
  disabled,
  marks,
}: RangeSliderProps) {
  const pct = Math.max(0, Math.min(100, ((value - min) / Math.max(1, max - min)) * 100));
  return (
    <div className="space-y-2">
      <div className="flex items-center gap-3">
        <div className="relative flex-1 flex items-center">
          <div className="w-full h-2 rounded-full bg-[#09090F] border border-white/10 overflow-hidden">
            <div
              className="h-full bg-gradient-to-r from-[#8B5CF6] to-[#6366F1]"
              style={{ width: `${pct}%` }}
            />
          </div>
          <input
            type="range"
            min={min}
            max={max}
            step={step}
            value={value}
            disabled={disabled}
            onChange={(e) => onChange(Number(e.target.value))}
            className="absolute inset-0 w-full opacity-0 cursor-pointer disabled:cursor-not-allowed"
          />
          <div
            className="pointer-events-none absolute w-4 h-4 rounded-full bg-white border-2 border-[#8B5CF6] shadow-[0_0_10px_rgba(139,92,246,0.6)] -translate-x-1/2"
            style={{ left: `${pct}%` }}
          />
        </div>
        <span className="min-w-[76px] text-right text-sm font-semibold text-[#F4F4F5] tabular-nums">
          {value}
          {unit ? ` ${unit}` : ''}
        </span>
      </div>
      {marks && marks.length > 0 && (
        <div className="flex items-center justify-between text-[11px] text-[#A1A1AA]">
          {marks.map((m) => (
            <button
              key={m.value}
              type="button"
              disabled={disabled}
              onClick={() => onChange(m.value)}
              className="hover:text-violet-300 transition-colors"
            >
              {m.label}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
