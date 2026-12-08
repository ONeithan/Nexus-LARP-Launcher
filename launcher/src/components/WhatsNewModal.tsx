import { useState } from 'react';
import { ChevronDown, ChevronUp, Sparkles, Zap } from 'lucide-react';
import { Modal } from './Modal';
import { StatusBadge } from './ui/StatusBadge';
import { useI18n } from '../i18n';

interface WhatsNewModalProps {
  open: boolean;
  onClose: () => void;
}

export const CURRENT_LAUNCHER_VERSION = '1.0.3';

export function WhatsNewModal({ open, onClose }: WhatsNewModalProps) {
  const { tr } = useI18n();
  const [showPrevious, setShowPrevious] = useState(false);

  const itemsV103 = [
    {
      badge: '4-in-1 Engine',
      title: tr(
        'LARP (NVIDIA + AMD) & Doomsday (NVIDIA + AMD) unificados',
        'Unified LARP (NVIDIA + AMD) & Doomsday (NVIDIA + AMD)',
      ),
      desc: tr(
        'Alterne na Tela Inicial entre LARP e Doomsday (0.7.1+) e entre canais NVIDIA e AMD mantendo seus saves, caches e settings.ini compartilhados.',
        'Switch between LARP and Doomsday (0.7.1+) and between NVIDIA & AMD directly on Home while sharing saves, caches, and settings.ini.',
      ),
    },
    {
      badge: '40+ FPS & Booster',
      title: tr(
        'Modo Ultra 40+ FPS + Nexus Turbo Booster & Escudo Anti-Crash 0x887A',
        'Ultra 40+ FPS Mode + Nexus Turbo Booster & 0x887A Anti-Crash Shield',
      ),
      desc: tr(
        'Novo modo "Ultra 40+ FPS" com alívio completo de RT/sombras/água/Async Compute aliado ao Nexus Turbo Booster (LARP_CORES=fast, DOOMSDAY_FEED_MERGE=1, DOOMSDAY_WC_KEEP_MB, DOOMSDAY_STREAMLINE_DIR), Escudo de Filas Seguras (DOOMSDAY_ONE_QUEUE=1 + DOOMSDAY_COPIES_ON_GRAPHICS=1) contra 0x887A0005/0006 e fix de áudio DOOMSDAY_RECORD_SIDE=off.',
        'New "Ultra 40+ FPS" preset combining full RT/shadow/water/Async Compute relief with Nexus Turbo Booster flags (LARP_CORES=fast, DOOMSDAY_FEED_MERGE=1, DOOMSDAY_WC_KEEP_MB, DOOMSDAY_STREAMLINE_DIR), Safe Queue Shield (DOOMSDAY_ONE_QUEUE=1 + DOOMSDAY_COPIES_ON_GRAPHICS=1) against 0x887A0005/0006 crashes, and DOOMSDAY_RECORD_SIDE=off.',
      ),
    },
    {
      badge: 'Graphics',
      title: tr(
        'Novos Controles Gráficos: Ray Tracing, Motion Blur, AMD Anti-Lag 2 e Intel XeSS',
        'New Graphics Controls: Ray Tracing, Motion Blur, AMD Anti-Lag 2 & Intel XeSS',
      ),
      desc: tr(
        'Adicionados controles diretos para ligar/desligar Ray Tracing, Motion Blur, AMD Anti-Lag 2 (LARP_ANTILAG2) e seletor de Frame Gen incluindo Intel XeSS.',
        'Added direct toggles for Ray Tracing batch control, Motion Blur On/Off, AMD Anti-Lag 2, and Intel XeSS in Frame Generator.',
      ),
    },
    {
      badge: 'Updates & Build ID',
      title: tr(
        'Detecção de Builds AMD & Exibição Real de Releases',
        'AMD Build Detection & Release Discovery Fix',
      ),
      desc: tr(
        'Versões de larp-amd e doomsday agora são identificadas automaticamente (CHANGELOG / pasta / --version), e todas as 14+ releases AMD aparecem imediatamente na aba Atualizações.',
        'larp-amd and doomsday versions are now auto-detected, and all 14+ AMD releases appear immediately in the Updates tab.',
      ),
    },
    {
      badge: 'Series S / X & i18n',
      title: tr(
        'Perfis Contextuais (Series S vs X), Botão de Controle e Inglês Completo',
        'Console-Contextual Profiles (Series S vs X), Controller Recheck & Full EN UI',
      ),
      desc: tr(
        'Perfis dedicados de Qualidade/Desempenho separados por console, botão "Verificar novamente" funcional ao vivo no aviso de controle e tradução EN completa em todas as abas.',
        'Dedicated Series S and Series X Quality/Performance presets, working live "Check again" controller re-poll, and full English translation across all tabs.',
      ),
    },
  ];

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={tr('O que há de novo — Nexus LARP Launcher v1.0.3', "What's New — Nexus LARP Launcher v1.0.3")}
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
              'Resumo rápido das novidades instaladas nesta atualização. Você pode reabrir esta janela clicando em v1.0.3 na barra superior ou em Configurações.',
              'Quick summary of new improvements in this update. Reopen anytime by clicking v1.0.3 in the title bar or Settings.',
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
            {tr('Ver novidades anteriores (v1.0.2 e v1.0.1)', 'View earlier highlights (v1.0.2 & v1.0.1)')}
          </button>
          {showPrevious && (
            <div className="mt-2 space-y-1.5 text-[11px] text-[#A1A1AA] bg-[#09090F] rounded-xl p-3 border border-white/10">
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
