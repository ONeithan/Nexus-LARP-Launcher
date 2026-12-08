import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.4';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV103 = [
    {
      badge: 'v1.0.4 · 30–45+ FPS (8 GB)',
      title: tr(
        'Fim do gargalo de VRAM 8 GB (PCIe Spill -> 0 MB)',
        '8 GB VRAM Bottleneck Fix (Zero PCIe Shared Spill)',
      ),
      desc: tr(
        'O modo "40+ FPS" agora calibra GPUs <= 8.5 GB com texture_detail = 2 levels down + stream_budget = 2048 MB + FG inicial Off (sem estourar 1.1 GB para RAM compartilhada), liberando 30–45+ FPS reais; Cache & Shaders também destaca 1024 MiB como recomendado oficial para 8 GB.',
        '"40+ FPS" now sets 2 levels down textures + 2048 MB stream_budget + initial FG Off on <= 8.5 GB GPUs to stop 1.1 GB PCIe shared-RAM thrashing and unlock 30–45+ real base FPS, with 1024 MiB nv-profile highlighted for 8 GB cards.',
      ),
    },
    {
      badge: 'v1.2.6-rc.2 & Doomsday',
      title: tr(
        'Novas flags LARP v1.2.6-rc.2 + Paralelismo Máximo no Doomsday NVIDIA',
        'LARP v1.2.6-rc.2 Performance Flags + Full Doomsday NVIDIA Parallelism',
      ),
      desc: tr(
        'Booster atualizado com LARP_DSP_REVERB=0 (menos CPU), LARP_NO_TEARING=1, LARP_PIPELINE_WAIT_MS=8 e LARP_WAIT_SPIN_US=50; no Doomsday NVIDIA, DOOMSDAY_ONE_QUEUE e DOOMSDAY_RECORD_SIDE=off agora são opt-in (automáticos apenas onde necessários) preservando 30–45 FPS nativos.',
        'Booster now injects LARP_DSP_REVERB=0, LARP_NO_TEARING=1, LARP_PIPELINE_WAIT_MS=8, and LARP_WAIT_SPIN_US=50; on Doomsday NVIDIA, DOOMSDAY_ONE_QUEUE and DOOMSDAY_RECORD_SIDE=off are opt-in so multi-queue and recording priority stay fast.',
      ),
    },
    {
      badge: 'AMD & Bug Fixes',
      title: tr(
        'Fix FSR vs XeSS na AMD (`Az0uss`) + Escudo 0x887A0005 / 0x887A0006',
        'AMD FSR vs XeSS Override Fix + 0x887A0005 / 0x887A0006 Shield',
      ),
      desc: tr(
        'Corrigido bug onde selecionar FSR como Frame Gen em larp-amd caía para XeSS (`libxess_fg.dll`); padrão AMD agora é FSR (mais rápido em 8 GB), `save_graphics_settings` grava no runtime ativo e Diagnóstico detecta `no list for the copy queue` / `amdxc64.dll`.',
        'Fixed AMD bug where choosing FSR Frame Gen still loaded XeSS (`libxess_fg.dll`); AMD defaults to FSR, `save_graphics_settings` targets the active runtime, and Diagnostics detects `no list for the copy queue` & `amdxc64.dll`.',
      ),
    },
    {
      badge: '4-in-1 & EN UI',
      title: tr(
        '4 Runtimes Unificados (LARP + Doomsday), Perfis S/X e Inglês Completo',
        'Unified 4-Runtime Switcher, Series S/X Profiles & Full EN UI',
      ),
      desc: tr(
        'Alternância rápida LARP/Doomsday x NVIDIA/AMD na Home compartilhando saves/cache, tradução 100% EN, Anti-Lag 2, XeSS, Motion Blur, Ray Tracing em lote, presets separados S/X e botão live de rechecagem de controle.',
        'Quick LARP/Doomsday x NVIDIA/AMD switching on Home sharing saves/cache, 100% EN UI, Anti-Lag 2, XeSS, Motion Blur, Ray Tracing toggles, S/X presets, and live controller re-check.',
      ),
    },
  ];

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr('O que há de novo — Nexus LARP Launcher v1.0.4', "What's New — Nexus LARP Launcher v1.0.4")}
      footer={
        <button
          type="button"
          onClick={onClose}
          className="nexus-play-glow px-5 py-2 rounded-xl text-xs font-semibold text-white cursor-pointer"
        >
          {tr('Entendi, bora jogar!', 'Got it!')}
        </button>
      }
    >
      <div className="space-y-4">
        <div className="rounded-xl bg-[#8B5CF6]/15 border border-[#8B5CF6]/35 p-3 flex items-center gap-2.5 text-xs text-[#E4E4E7]">
          <Sparkles className="w-4 h-4 text-[#A78BFA] shrink-0" />
          <span>
            {tr(
              'Resumo rápido das novidades instaladas nesta atualização. Você pode reabrir esta janela clicando em v1.0.4 na barra superior ou em Configurações.',
              'Quick summary of new improvements in this update. Reopen anytime by clicking v1.0.4 in the title bar or Settings.',
            )}
          </span>
        </div>

        <div className="space-y-2.5 max-h-[340px] overflow-y-auto pr-1">
          {itemsV103.map((item) => (
            <div
              key={item.title}
              className="rounded-xl bg-[#09090F] border border-white/10 p-3.5 space-y-1 text-xs"
            >
              <div className="flex flex-wrap items-center gap-2">
                <StatusBadge tone="purple">{item.badge}</StatusBadge>
                <span className="font-bold text-white flex items-center gap-1">
                  <Zap className="w-3.5 h-3.5 text-[#FBBF24]" />
                  {item.title}
                </span>
              </div>
              <p className="text-[#A1A1AA] leading-relaxed">{item.desc}</p>
            </div>
          ))}
        </div>

        <div className="border-t border-white/10 pt-2">
          <button
            type="button"
            onClick={() => setShowPrevious((v) => !v)}
            className="text-xs text-[#A78BFA] hover:underline flex items-center gap-1"
          >
            {showPrevious ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
            {tr('Ver novidades anteriores (v1.0.3, v1.0.2 e v1.0.1)', 'View earlier highlights (v1.0.3, v1.0.2 & v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
              <div>
                <strong className="text-white">v1.0.3:</strong>{' '}
                {tr(
                  '4 Runtimes unificados (LARP + Doomsday NVIDIA/AMD), Modo Ultra 40+ FPS, tradução EN completa, Anti-Lag 2, XeSS, Motion Blur, Ray Tracing em lote e perfis S/X.',
                  'Unified 4 Runtimes (LARP + Doomsday NVIDIA/AMD), Ultra 40+ FPS Mode, full EN translation, Anti-Lag 2, XeSS, Motion Blur, RT toggle, and S/X profiles.',
                )}
              </div>
              <div>
                <strong className="text-white">v1.0.2:</strong>{' '}
                {tr(
                  'Integração inicial iceboerg00/larp-amd, switcher NVIDIA | AMD e otimizações Radeon.',
                  'Initial iceboerg00/larp-amd integration, NVIDIA | AMD switcher, and Radeon optimizations.',
                )}
              </div>
              <div>
                <strong className="text-white">v1.0.1:</strong>{' '}
                {tr(
                  'Auto-atualizador do launcher, Dualidade de Shaders, Discord Rich Presence automático e correção de falso Stop Session / JOGAR.',
                  'Launcher auto-updater, Shader Duality, automatic Discord Rich Presence, and false Stop Session / PLAY fixes.',
                )}
              </div>
            </div>
          )}
        </div>
      </div>
    </Modal>
  );
}
