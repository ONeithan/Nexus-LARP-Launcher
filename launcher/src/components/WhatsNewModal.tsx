import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.10';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV1010 = [
    {
      badge: 'v1.0.10 · Adaptive Streaming (Texturas Pós-Prólogo) + WDDM/X3D',
      title: tr(
        'Correção das 21M recusas de streaming + Auto-ajuste 1440p→1080p + Perfis RAM/VRAM/NVMe',
        'Streaming Pager Refusal Fix + Monitor Resolution Clamp + RAM/VRAM/NVMe Profiles',
      ),
      desc: tr(
        'Detecta automaticamente saturação do pager (~2376 MB no padrão 8 GB que causava texturas/objetos faltando pós-Lucia) e recomenda 3000–3200 MB seguros via --stream-budget; impede super-sampling acima do monitor (1440p em 1080p); lê DXGI WDDM ao vivo, topologia de RAM (Flex Mode) e link PCIe; e inclui Modos Original / Nexus Optimized / Research (LARP_CARD_TIMES=1) + guarda >= 100 GB livres no NVMe.',
        'Detects streaming pager saturation (~2376 MB auto cap on 8 GB causing missing world textures) and safely adapts --stream-budget to 3000–3200 MB; clamps oversized render resolution to monitor size; inspects live DXGI WDDM budgets, SMBIOS Flex Mode RAM & PCIe link; adds Original / Nexus Optimized / Research modes & 100 GB NVMe free-space guard.',
      ),
    },
    {
      badge: 'v1.0.10 · Nexus Project Manager + Failure Intelligence',
      title: tr(
        'Gerenciador Universal de Projetos & Engines + Correlação de Falhas + FPS Base vs FG',
        'Universal Projects & Engines Manager + Failure Intelligence + Base vs FG Split',
      ),
      desc: tr(
        'Nova aba Projetos & Engines para adicionar repositórios GitHub/GitLab/Codeberg/Release ou pastas locais, validar compatibilidade real, instalar múltiplas versões com rollback sem tocar nos saves e exportar/importar manifests JSON. No Diagnóstico: FPS Base separado de FPS Apresentado (FG efetivo), P50/P95/P99/1% low, Incidentes Correlacionados (0x887A0005/0006, IDs D3D12) e alerta 1-clique na Home.',
        'New Projects & Engines tab to add GitHub/GitLab/Codeberg/Release or local installs, inspect real binary compatibility, manage multi-version rollbacks safely and share JSON adapter manifests. Diagnostics now separates Base vs Presented FG FPS, adds P50/P95/P99/1% low, Failure Intelligence correlation and 1-click Home fix.',
      ),
    },
  ];

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr(
        `O que há de novo — Nexus LARP Launcher v${CURRENT_LAUNCHER_VERSION}`,
        `What's New — Nexus LARP Launcher v${CURRENT_LAUNCHER_VERSION}`,
      )}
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
              `Resumo rápido das novidades instaladas nesta atualização. Você pode reabrir esta janela clicando em v${CURRENT_LAUNCHER_VERSION} na barra superior ou em Configurações.`,
              `Quick summary of new improvements in this update. Reopen anytime by clicking v${CURRENT_LAUNCHER_VERSION} in the title bar or Settings.`,
            )}
          </span>
        </div>

        <div className="space-y-2.5 max-h-[340px] overflow-y-auto pr-1">
          {itemsV1010.map((item) => (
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
            {tr('Ver novidades anteriores (v1.0.9, v1.0.8, v1.0.7, v1.0.6, v1.0.5, v1.0.4, v1.0.3, v1.0.2 e v1.0.1)', 'View earlier highlights (v1.0.9 through v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
              <div>
                <strong className="text-white">v1.0.9:</strong>{' '}
                {tr(
                  'Fix de object_detail_distance (0.75/0.5), DLSS Preset E/K/M, Monitor/Liberador de VRAM em 2º plano, Desinstalar LARP em 3 modos c/ backup, Inspetor dinâmico cruzado c/ logs e fix de quebra de badges.',
                  'object_detail_distance 0.75/0.5 fix, DLSS Preset E/K/M, Background VRAM Monitor, 3-mode Clean Uninstall LARP, diagnostics-linked Option Inspector, and wrapped badge fixes.',
                )}
              </div>
              <div>
                <strong className="text-white">v1.0.8:</strong>{' '}
                {tr(
                  'Escudo Anti-2FPS em 8 GB VRAM (LARP_KEPT_MIPS_MB=128, bvh_quality=low, 2 levels down em FG 3×+, LARP_ONE_QUEUE OFF em NVIDIA), 3 canais separados em Atualizações, fix do Wizard Inicial e splash dinâmico.',
                  '8 GB VRAM Anti-2FPS Shield, 3 separated Updates channels, first-run wizard loop fix, and dynamic splash version.',
                )}
              </div>
              <div>
                <strong className="text-white">v1.0.7:</strong>{' '}
                {tr(
                  'Suporte completo ao LarpCity v1.3.0 (NVIDIA & AMD), Booster nativo sem Doomsday na UI, 40+ FPS seguro no Pause, cache GitHub Zero-403, confirmação antes de atualizar e Discord 2 estados.',
                  'Full LarpCity v1.3.0 (NVIDIA & AMD) support, clean LARP-only Booster UI, pause-safe 40+ FPS, Zero-403 GitHub cache, ask-before-update modal, and 2-state Discord RPC.',
                )}
              </div>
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
