import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.13';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV1013 = [
    {
      badge: 'Nexus Hydra',
      title: tr('Histórico de pipelines do híbrido anterior', 'Pipeline history from the previous hybrid'),
      desc: tr('Aproveita as pipelines já usadas pelo híbrido test1 na preparação do Hydra.', 'Reuses pipelines seen by the test1 hybrid when preparing Hydra.'),
    },
    {
      badge: tr('Diagnóstico', 'Diagnostics'),
      title: tr('Histórico e pressão de memória de vídeo', 'Session history and video memory pressure'),
      desc: tr('Compare sessões e exporte os logs. Em placas de até 8 GB, o modo adaptativo considera quedas persistentes junto ao limite de VRAM ao preparar a próxima sessão.', 'Compare sessions and export logs. On cards up to 8 GB, adaptive mode considers sustained drops near the VRAM budget when preparing the next session.'),
    },
    {
      badge: 'OptiScaler',
      title: tr('Geração de quadros no launcher', 'Frame generation in the launcher'),
      desc: tr('Em Gráficos, instale o OptiScaler ou ajuste a instalação existente. Escolha upscaler, entrada, saída e HUD Fix antes de jogar.', 'Under Graphics, install OptiScaler or configure your existing setup. Select the upscaler, input, output and HUD Fix before starting the game.'),
    },
    {
      badge: tr('Atualizações', 'Updates'),
      title: tr('Versão instalada após atualização incremental', 'Installed version after an incremental update'),
      desc: tr('A Central identifica pacotes de teste mesmo quando o BUILD.txt pertence à versão de base.', 'Updates identifies test packages even when BUILD.txt belongs to the base release.'),
    },
  ];
  const itemsV1011 = [
    {
      badge: 'v1.0.11 · Canal Experimental + Auditoria Técnica',
      title: tr(
        'Engine LARP Experimental v1.3.0-exp.1 (PR #2811 NVIDIA) + Correções de Auditoria',
        'Isolated Experimental Engine v1.3.0-exp.1 (PR #2811 NVIDIA) + Audit Fixes',
      ),
      desc: tr(
        'Canal experimental isolado compilado a partir do upstream main (commit 1243a7b0, incluindo PR #2811 / 038c34ec contra objetos pretos/flickering em mesh shaders NVIDIA) sem alterar sua v1.3.0 original. Traz ainda medição per-PID PDH de VRAM em 2º plano (alerta na Home apenas acima de 4 GB reais), matemática exata de resolução (+77,78% / -43,75% com respeito a espelhamento/DSR) e banner de texturas calibrado.',
        'Isolated experimental build compiled from upstream main (commit 1243a7b0, including PR #2811 / 038c34ec fixing black/flickering NVIDIA mesh-shader objects) preserving original v1.3.0 untouched. Also adds per-PID PDH background VRAM tracking (>4 GB real threshold), exact pixel math (+77.78% / -43.75% without blocking mirroring/DSR), and a calibrated texture alert banner.',
      ),
    },
    {
      badge: 'v1.0.11 · Game Picture, Multi-Monitor & en-US 100%',
      title: tr(
        'Modo Game Picture + Seleção de Monitor (Launcher/Jogo/Big Picture) + Cursor/Foco + Inglês Completo',
        'Game Picture Mode + Per-Target Monitor Selector + Focus/Cursor Fix + 100% English UI',
      ),
      desc: tr(
        'Novo Modo Game Picture navegável 100% pelo controle (D-Pad/LB/RB/A/B) estilo console; escolha de monitor independente para Launcher, Jogo e Game Picture com fallback automático para a tela principal; launcher sempre maximizado; entrega de foco/cursor limpa ao abrir o jogo sem travar o ponteiro; cards de atualização LARP + Launcher na Home; e tradução completa en-US.',
        'New controller-first Game Picture Mode (D-Pad/LB/RB/A/B navigation); independent monitor selection for Launcher, Game, and Game Picture with automatic primary-display fallback; maximized startup; clean single-shot focus & cursor handoff on game launch; combined LARP + Launcher Home update cards; and complete 100% English localization.',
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
          {itemsV1013.map((item) => (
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
            {tr('Ver novidades anteriores (v1.0.11 a v1.0.1)', 'View earlier highlights (v1.0.11 through v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
              <div>
                {itemsV1011.map(item => <p key={item.title}>{item.title}</p>)}
                <strong className="text-white">v1.0.10:</strong>{' '}
                {tr(
                  'Nexus Adaptive Streaming (--stream-budget), Nexus Project Manager & Adaptadores JSON, Failure Intelligence, separação FPS Base vs FG, DXGI WDDM/Flex Mode/PCIe e Modos Original / Optimized / Research.',
                  'Nexus Adaptive Streaming (--stream-budget), Nexus Project Manager & JSON Adapters, Failure Intelligence, Base vs FG FPS split, DXGI WDDM/Flex Mode/PCIe inspection, and Original / Optimized / Research modes.',
                )}
              </div>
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
