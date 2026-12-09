import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.7';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV103 = [
    {
      badge: 'v1.0.7 · LARP v1.3.0 Oficial (NVIDIA & AMD)',
      title: tr(
        'Suporte completo ao LarpCity v1.3.0 (NVIDIA & AMD) + Booster turbinado sem Doomsday no menu',
        'Full LarpCity v1.3.0 Support (NVIDIA & AMD) + Native Booster Upgrades (Clean LARP-Only UI)',
      ),
      desc: tr(
        'Repositório atualizado para larpcity/larp exibindo NVIDIA v1.3.0 e AMD v1.3.0 Oficiais + fork iceboerg00/larp-amd, verificação SHA-256 dos checksums v1.3.0 e novos flags nativos do Booster (LARP_OPT_SKIP_UNTOUCHED_LISTS=1, LARP_DSTORAGE_CACHE_GB, LARP_ONE_QUEUE opt-in), removendo o switcher do Doomsday da interface.',
        'Updated upstream to larpcity/larp showing official NVIDIA & AMD v1.3.0 builds alongside iceboerg00/larp-amd, v1.3.0 SHA-256 verification, and native v1.3.0 Booster flags (LARP_OPT_SKIP_UNTOUCHED_LISTS=1, LARP_DSTORAGE_CACHE_GB, opt-in LARP_ONE_QUEUE) while removing the Doomsday UI clutter.',
      ),
    },
    {
      badge: 'v1.0.7 · Pause Seguro, Zero-403 & Discord 2 Estados',
      title: tr(
        'Preset 40+ FPS sem bugar Pause/Iluminação, Zero HTTP 403, Confirmação antes de Atualizar & Discord 2 Estados',
        'Pause-Safe Zero-Flicker 40+ FPS, Zero-403 GitHub Cache, Ask-Before-Update & 2-State Discord RPC',
      ),
      desc: tr(
        'Removidas chaves When::Reset (mirror, water_simulation, subsurface, volumetrics_lighting) do 40+ FPS, limpeza automática de card_budget/stream_budget antigos dentro do profiles.json, Desempenho máximo calibrado para 936p, cache GitHub de 30 min + ETag contra HTTP 403, modal perguntando antes de atualizar o launcher e Discord diferenciando "Launcher aberto" vs "Jogando Grand Theft Auto VI".',
        'Removed When::Reset keys from 40+ FPS to fix pause glitches, auto-cleaned legacy budgets inside profiles.json, tuned Max Performance to 936p, added 30-min GitHub disk cache + ETag against HTTP 403, added confirmation prompt before launcher self-update, and upgraded Discord RPC to show Launcher Open vs Playing GTA VI.',
      ),
    },
  ];

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr('O que há de novo — Nexus LARP Launcher v1.0.7', "What's New — Nexus LARP Launcher v1.0.7")}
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
              'Resumo rápido das novidades instaladas nesta atualização. Você pode reabrir esta janela clicando em v1.0.7 na barra superior ou em Configurações.',
              'Quick summary of new improvements in this update. Reopen anytime by clicking v1.0.7 in the title bar or Settings.',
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
            {tr('Ver novidades anteriores (v1.0.6, v1.0.5, v1.0.4, v1.0.3, v1.0.2 e v1.0.1)', 'View earlier highlights (v1.0.6, v1.0.5, v1.0.4, v1.0.3, v1.0.2 & v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
              <div>
                <strong className="text-white">v1.0.6:</strong>{' '}
                {tr(
                  'Remoção de --card-budget 6144 e LARP_KEPT_MIPS_MB=0, remoção de 5 chaves de flicker de iluminação/sombras e auto-limpeza na abertura.',
                  'Removed --card-budget 6144 and LARP_KEPT_MIPS_MB=0, removed 5 lighting/shadow flicker keys, and added startup INI auto-sanitizer.',
                )}
              </div>
              <div>
                <strong className="text-white">v1.0.5:</strong>{' '}
                {tr(
                  'stream_budget = default, remoção de flags experimentais e 7 chaves [untested] agressivas, import 1-clique do Doomsday na Home e doomsday.exe nvprofile.',
                  'stream_budget = default, removed experimental env flags and 7 aggressive [untested] keys, 1-click Doomsday Home import and doomsday.exe nvprofile.',
                )}
              </div>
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
