import { convertFileSrc } from '@tauri-apps/api/core';

interface HeroBannerProps {
  larpVersion: string;
  consoleProfile: string;
  customCoverPath: string | null;
  onChangeCover?: () => void;
}

export function HeroBanner({
  larpVersion,
  consoleProfile,
  customCoverPath,
  onChangeCover,
}: HeroBannerProps) {
  const coverUrl = customCoverPath ? convertFileSrc(customCoverPath) : null;
  const consoleLabel = consoleProfile === 'series-s' ? 'Series S' : 'Series X';

  return (
    <div className="relative h-56 rounded-2xl overflow-hidden border border-[#25283d] bg-[#0e101a] shadow-2xl group">
      {coverUrl ? (
        <img
          src={coverUrl}
          alt="Capa personalizada"
          className="absolute inset-0 w-full h-full object-cover opacity-85"
        />
      ) : (
        <svg
          viewBox="0 0 1200 420"
          preserveAspectRatio="xMidYMid slice"
          className="absolute inset-0 w-full h-full"
        >
          <defs>
            <linearGradient id="viceSky" x1="0%" y1="0%" x2="100%" y2="100%">
              <stop offset="0%" stopColor="#1b103f" />
              <stop offset="45%" stopColor="#3b1d6e" />
              <stop offset="78%" stopColor="#8b2a7d" />
              <stop offset="100%" stopColor="#f59e0b" stopOpacity="0.65" />
            </linearGradient>
            <radialGradient id="sunGlow" cx="72%" cy="48%" r="42%">
              <stop offset="0%" stopColor="#fb7185" stopOpacity="0.85" />
              <stop offset="50%" stopColor="#7c3aed" stopOpacity="0.35" />
              <stop offset="100%" stopColor="#090a0f" stopOpacity="0" />
            </radialGradient>
            <linearGradient id="oceanFade" x1="0" y1="0" x2="0" y2="1">
              <stop offset="0%" stopColor="#141628" stopOpacity="0.4" />
              <stop offset="100%" stopColor="#090a0f" stopOpacity="0.98" />
            </linearGradient>
          </defs>
          <rect width="1200" height="420" fill="url(#viceSky)" />
          <rect width="1200" height="420" fill="url(#sunGlow)" />
          <circle cx="860" cy="200" r="95" fill="#fb7185" opacity="0.28" />
          {/* Skyline minimalista Vice */}
          <path
            d="M0 320 L0 265 L48 265 L48 235 L96 235 L96 270 L145 270 L145 205 L195 205 L195 255 L260 255 L260 190 L310 190 L310 260 L410 260 L410 220 L465 220 L465 275 L590 275 L590 235 L640 235 L640 280 L760 280 L760 215 L815 215 L815 268 L930 268 L930 225 L985 225 L985 270 L1080 270 L1080 210 L1145 210 L1145 265 L1200 265 L1200 420 L0 420 Z"
            fill="#0b0d17"
            opacity="0.88"
          />
          {/* Palmeiras silhueta */}
          <path
            d="M140 420 Q152 310 175 210 M175 210 Q140 195 110 215 M175 210 Q155 170 125 175 M175 210 Q195 170 228 182 M175 210 Q210 205 235 230"
            stroke="#080910"
            strokeWidth="7"
            fill="none"
            strokeLinecap="round"
          />
          <path
            d="M1040 420 Q1025 305 1002 198 M1002 198 Q965 180 936 202 M1002 198 Q985 158 952 162 M1002 198 Q1035 162 1068 175 M1002 198 Q1042 195 1070 222"
            stroke="#080910"
            strokeWidth="8"
            fill="none"
            strokeLinecap="round"
          />
          <rect y="250" width="1200" height="170" fill="url(#oceanFade)" />
        </svg>
      )}

      <div className="absolute inset-0 bg-gradient-to-t from-[#090a0f] via-[#090a0f]/45 to-transparent" />

      <div className="relative h-full flex flex-col justify-between p-5">
        <div className="flex items-center justify-between">
          <span className="px-2.5 py-1 rounded-full text-[11px] font-semibold bg-black/50 backdrop-blur-md border border-white/10 text-violet-200">
            Compatibility Layer Manager
          </span>
          {onChangeCover && (
            <button
              onClick={onChangeCover}
              className="opacity-0 group-hover:opacity-100 transition-opacity px-2.5 py-1 rounded-lg text-[11px] font-medium bg-black/60 hover:bg-black/80 text-slate-200 border border-white/15"
            >
              Alterar imagem local
            </button>
          )}
        </div>

        <div>
          <h1 className="text-2xl font-bold tracking-tight text-white drop-shadow">
            Grand Theft Auto VI
          </h1>
          <p className="text-xs text-slate-300 mt-0.5">
            LARP {larpVersion} · {consoleLabel}
          </p>
        </div>
      </div>
    </div>
  );
}
