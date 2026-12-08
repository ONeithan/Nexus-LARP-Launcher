import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.5';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV103 = [
    {
      badge: 'v1.0.5 · Zero Flicker',
      title: tr(
        'Fim do pisca-pisca de texturas, sombras e tela (stream_budget = default)',
        'Zero Texture / Shadow / Screen Flicker Fix (stream_budget = default)',
      ),
      desc: tr(
        'Em GPUs 8 GB+, stream_budget volta para default (eliminando 60M+ recusas/min de streaming) com texturas 1 level down; removidas flags experimentais (LARP_COPY_MEMO, LARP_QUAD_PREWARM, LARP_WAIT_SPIN_US, LARP_PIPELINE_WAIT_MS, LARP_NO_TEARING) e 7 chaves [untested] agressivas (vrs_enabled, async_compute, small_cull, world_height_shadow etc.).',
        'Restores stream_budget = default on 8 GB+ GPUs with 1 level down textures (eliminating 60M+/min stream refusals), removes unstable experimental env flags and aggressive [untested] keys, and automatically resets them to default when applying presets.',
      ),
    },
    {
      badge: 'Doomsday na Home · 30–45+ FPS',
      title: tr(
        'Importação 1-clique do Doomsday na Home + suporte a doomsday.exe nvprofile',
        '1-Click Doomsday Import on Home + doomsday.exe nvprofile Support',
      ),
      desc: tr(
        'Alterne para Doomsday na Tela Inicial e importe sua pasta ou .zip direto acima do botão JOGAR para sair do teto de ~21 FPS de CPU do LARP v1.2.4 e alcançar 30–45+ FPS base; Cache & Shaders agora também suporta doomsday.exe nvprofile.',
        'Switch to Doomsday directly on Home and import its folder or .zip right above PLAY to unlock 30–45+ real base FPS; Cache & Shaders also supports doomsday.exe nvprofile.',
      ),
    },
  ];

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr('O que há de novo — Nexus LARP Launcher v1.0.5', "What's New — Nexus LARP Launcher v1.0.5")}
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
              'Resumo rápido das novidades instaladas nesta atualização. Você pode reabrir esta janela clicando em v1.0.5 na barra superior ou em Configurações.',
              'Quick summary of new improvements in this update. Reopen anytime by clicking v1.0.5 in the title bar or Settings.',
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
            {tr('Ver novidades anteriores (v1.0.4, v1.0.3, v1.0.2 e v1.0.1)', 'View earlier highlights (v1.0.4, v1.0.3, v1.0.2 & v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
              <div>
                <strong className="text-white">v1.0.4:</strong>{' '}
                {tr(
                  'Fix AMD FSR vs XeSS, 1024 MiB recomendado para 8 GB, LARP_DSP_REVERB=0 e paralelismo Doomsday NVIDIA.',
                  'AMD FSR vs XeSS fix, 1024 MiB 8 GB Shader Heap tip, LARP_DSP_REVERB=0, and Doomsday NVIDIA parallelism.',
                )}
              </div>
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
