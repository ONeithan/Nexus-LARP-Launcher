import { useState } from 'react';
import { useI18n } from '../../i18n';

export interface ChartSeriesPoint {
  label: string;
  value: number;
  secondaryValue?: number;
}

interface TelemetryChartProps {
  title: string;
  unit: string;
  points: ChartSeriesPoint[];
  accentColor: string;
  referenceLine?: { value: number; label: string; color?: string };
  minOverride?: number;
  maxOverride?: number;
  height?: number;
}

export function TelemetryChart({
  title,
  unit,
  points,
  accentColor,
  referenceLine,
  minOverride,
  maxOverride,
  height = 170,
}: TelemetryChartProps) {
  const { tr } = useI18n();
  const [hoverIdx, setHoverIdx] = useState<number | null>(null);

  if (points.length === 0) {
    return (
      <div className="nexus-panel rounded-2xl p-4 flex flex-col justify-between min-h-[200px]">
        <div className="text-sm font-semibold text-[#F4F4F5]">{title}</div>
        <div className="text-sm text-[#A1A1AA] py-8 text-center">
          {tr('Indisponível no log atual (nenhuma amostra registrada).', 'Unavailable in current log (no telemetry samples recorded).')}
        </div>
      </div>
    );
  }

  const W = 560;
  const H = height;
  const PAD_L = 42;
  const PAD_R = 14;
  const PAD_T = 14;
  const PAD_B = 26;

  const vals = points.map((p) => p.value);
  const rawMin = minOverride ?? Math.min(...vals, referenceLine?.value ?? Infinity);
  const rawMax = maxOverride ?? Math.max(...vals, referenceLine?.value ?? -Infinity);
  const minV = Number.isFinite(rawMin) ? Math.max(0, rawMin * 0.9) : 0;
  const maxV = Number.isFinite(rawMax) && rawMax > minV ? rawMax * 1.08 : minV + 10;

  const plotW = W - PAD_L - PAD_R;
  const plotH = H - PAD_T - PAD_B;

  const toX = (i: number) =>
    points.length === 1 ? PAD_L + plotW / 2 : PAD_L + (i / (points.length - 1)) * plotW;
  const toY = (v: number) =>
    PAD_T + plotH - ((v - minV) / Math.max(0.0001, maxV - minV)) * plotH;

  const linePath = points
    .map((p, i) => `${i === 0 ? 'M' : 'L'} ${toX(i).toFixed(1)} ${toY(p.value).toFixed(1)}`)
    .join(' ');
  const areaPath = `${linePath} L ${toX(points.length - 1).toFixed(1)} ${(PAD_T + plotH).toFixed(1)} L ${toX(0).toFixed(1)} ${(PAD_T + plotH).toFixed(1)} Z`;

  const gradId = `grad-${title.replace(/[^a-z0-9]/gi, '').toLowerCase()}`;
  const hovered = hoverIdx !== null ? points[hoverIdx] : points[points.length - 1];

  return (
    <div className="nexus-panel rounded-2xl p-4 space-y-2.5">
      <div className="flex items-center justify-between gap-3">
        <div>
          <div className="text-sm font-semibold text-[#F4F4F5]">{title}</div>
          <div className="text-xs text-[#A1A1AA]">
            {points.length} amostra(s) reais de `play.log`
          </div>
        </div>
        <div className="text-right">
          <div className="text-base font-bold text-[#F4F4F5] tabular-nums">
            {hovered.value.toFixed(unit === 'fps' || unit === 'ms' ? 1 : 0)} {unit}
          </div>
          <div className="text-[11px] text-[#A1A1AA]">{hovered.label}</div>
        </div>
      </div>

      <div className="relative w-full">
        <svg viewBox={`0 0 ${W} ${H}`} className="w-full h-auto overflow-visible">
          <defs>
            <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor={accentColor} stopOpacity="0.42" />
              <stop offset="100%" stopColor={accentColor} stopOpacity="0.02" />
            </linearGradient>
          </defs>

          {/* Grid horizontal */}
          {[0, 0.5, 1].map((t) => {
            const val = minV + (maxV - minV) * (1 - t);
            const y = PAD_T + plotH * t;
            return (
              <g key={t}>
                <line
                  x1={PAD_L}
                  x2={W - PAD_R}
                  y1={y}
                  y2={y}
                  stroke="rgba(255,255,255,0.07)"
                  strokeDasharray="3 3"
                />
                <text
                  x={PAD_L - 6}
                  y={y + 4}
                  textAnchor="end"
                  fill="#A1A1AA"
                  fontSize="10"
                >
                  {val.toFixed(0)}
                </text>
              </g>
            );
          })}

          {referenceLine && (
            <g>
              <line
                x1={PAD_L}
                x2={W - PAD_R}
                y1={toY(referenceLine.value)}
                y2={toY(referenceLine.value)}
                stroke={referenceLine.color ?? '#FBBF24'}
                strokeWidth="1.5"
                strokeDasharray="6 4"
              />
              <text
                x={W - PAD_R}
                y={Math.max(12, toY(referenceLine.value) - 5)}
                textAnchor="end"
                fill={referenceLine.color ?? '#FBBF24'}
                fontSize="10"
              >
                {referenceLine.label}
              </text>
            </g>
          )}

          <path d={areaPath} fill={`url(#${gradId})`} />
          <path d={linePath} fill="none" stroke={accentColor} strokeWidth="2.4" strokeLinejoin="round" />

          {hoverIdx !== null && (
            <g>
              <line
                x1={toX(hoverIdx)}
                x2={toX(hoverIdx)}
                y1={PAD_T}
                y2={PAD_T + plotH}
                stroke="rgba(255,255,255,0.28)"
                strokeDasharray="2 2"
              />
              <circle
                cx={toX(hoverIdx)}
                cy={toY(points[hoverIdx].value)}
                r="4.5"
                fill={accentColor}
                stroke="#ffffff"
                strokeWidth="1.5"
              />
            </g>
          )}

          {/* Hitboxes invisíveis para tooltip precisa sem poluir */}
          {points.map((p, i) => (
            <rect
              key={`${p.label}-${i}`}
              x={toX(i) - Math.max(4, plotW / points.length / 2)}
              y={PAD_T}
              width={Math.max(8, plotW / points.length)}
              height={plotH}
              fill="transparent"
              onMouseEnter={() => setHoverIdx(i)}
              onMouseLeave={() => setHoverIdx(null)}
            />
          ))}

          <text x={PAD_L} y={H - 6} fill="#A1A1AA" fontSize="10">
            {points[0].label}
          </text>
          <text x={W - PAD_R} y={H - 6} textAnchor="end" fill="#A1A1AA" fontSize="10">
            {points[points.length - 1].label}
          </text>
        </svg>
      </div>
    </div>
  );
}
