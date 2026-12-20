import { useEffect, useRef, useState } from 'react';
import {
  Check,
  Code2,
  Copy,
  FileText,
  Image as ImageIcon,
  Link2,
  Lock,
  Palette,
  Pin,
  ScanFace,
  Search,
  Trash2,
  X,
} from 'lucide-react';
import { AnimatePresence, motion, useReducedMotion } from 'motion/react';
import type { RichClipboardCard, RichClipboardKind } from '../config/types';
import type { TranslationKey } from '../i18n';
import { useI18n } from '../i18n/I18nContext';

interface ClipboardStripProps {
  open: boolean;
  items: RichClipboardCard[];
  copiedKey: string | null;
  lockedByHello?: boolean;
  helloVerifying?: boolean;
  helloGuardEnabled?: boolean;
  onUnlockWithHello?: () => void;
  onLockWithHello?: () => void;
  onCopy: (text: string, key: string, toastMsg: string) => void;
  onCopyImage?: (card: RichClipboardCard) => void;
  onTogglePin: (id: number) => void;
  onDelete: (id: number) => void;
  onClose: () => void;
}

const FILTERS: Array<{ id: 'all' | RichClipboardKind; labelKey: TranslationKey }> = [
  { id: 'all', labelKey: 'clipboard.filter.all' },
  { id: 'text', labelKey: 'clipboard.filter.text' },
  { id: 'color', labelKey: 'clipboard.filter.color' },
  { id: 'link', labelKey: 'clipboard.filter.link' },
  { id: 'image', labelKey: 'clipboard.filter.image' },
  { id: 'code', labelKey: 'clipboard.filter.code' },
];

function KindIcon({ kind }: { kind: RichClipboardKind }) {
  switch (kind) {
    case 'color':
      return <Palette className="h-3 w-3 text-amber-300" />;
    case 'link':
      return <Link2 className="h-3 w-3 text-sky-300" />;
    case 'image':
      return <ImageIcon className="h-3 w-3 text-emerald-300" />;
    case 'code':
      return <Code2 className="h-3 w-3 text-indigo-300" />;
    default:
      return <FileText className="h-3 w-3 text-zinc-300" />;
  }
}

export function ClipboardStrip({
  open,
  items,
  copiedKey,
  lockedByHello = false,
  helloVerifying = false,
  helloGuardEnabled = false,
  onUnlockWithHello,
  onLockWithHello,
  onCopy,
  onCopyImage,
  onTogglePin,
  onDelete,
  onClose,
}: ClipboardStripProps) {
  const prefersReducedMotion = useReducedMotion();
  const { t } = useI18n();
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<'all' | RichClipboardKind>('all');
  const searchRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    if (!open) return;
    const timer = window.setTimeout(() => searchRef.current?.focus(), 60);
    return () => window.clearTimeout(timer);
  }, [open]);

  const filtered = items
    .filter((item) => {
      if (filter !== 'all' && item.kind !== filter) return false;
      if (!query.trim()) return true;
      const q = query.toLowerCase();
      return (
        item.title.toLowerCase().includes(q) ||
        item.content.toLowerCase().includes(q) ||
        item.sourceApp.toLowerCase().includes(q)
      );
    })
    .sort((a, b) => Number(Boolean(b.pinned)) - Number(Boolean(a.pinned)));

  return (
    <AnimatePresence>
      {open && (
        <motion.section
          role="dialog"
          aria-label={t('clipboard.dialogAria')}
          data-testid="clipboard-strip"
          initial={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 24 }}
          animate={{ opacity: 1, y: 0 }}
          exit={prefersReducedMotion ? { opacity: 0 } : { opacity: 0, y: 20 }}
          transition={
            prefersReducedMotion
              ? { duration: 0.14 }
              : { type: 'spring', stiffness: 360, damping: 32 }
          }
          className="fixed right-5 bottom-5 left-5 z-50 mx-auto max-w-[1080px] overflow-hidden rounded-[22px] border border-white/[0.10] bg-[#08090E]/94 shadow-[0_28px_72px_rgba(0,0,0,0.74)] backdrop-blur-2xl"
        >
          {/* Top Search & Interactive Filter Bar */}
          <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-3">
            <div className="flex h-[34px] min-w-[200px] flex-1 items-center gap-2 rounded-full border border-white/[0.09] bg-white/[0.05] px-3.5">
              <Search className="h-3.5 w-3.5 shrink-0 text-zinc-400" />
              <input
                ref={searchRef}
                type="text"
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder={t('clipboard.searchPlaceholder')}
                aria-label={t('clipboard.searchAria')}
                className="w-full bg-transparent text-[11.5px] text-white outline-none placeholder:text-zinc-500"
              />
              {query && (
                <button
                  type="button"
                  onClick={() => setQuery('')}
                  aria-label={t('clipboard.clearSearchAria')}
                  className="text-zinc-400 hover:text-white"
                >
                  <X className="h-3 w-3" />
                </button>
              )}
            </div>

            <div className="flex flex-wrap items-center gap-1" role="tablist" aria-label={t('clipboard.filterAria')}>
              {FILTERS.map((f) => {
                const active = filter === f.id;
                return (
                  <button
                    key={f.id}
                    type="button"
                    role="tab"
                    aria-selected={active}
                    onClick={() => setFilter(f.id)}
                    className={`rounded-full px-2.5 py-1 text-[11px] font-medium whitespace-nowrap transition-colors ${
                      active
                        ? 'bg-white text-black font-semibold'
                        : 'bg-white/[0.05] text-zinc-400 hover:bg-white/[0.10] hover:text-white'
                    }`}
                  >
                    {t(f.labelKey)}
                  </button>
                );
              })}
            </div>

            <div className="flex shrink-0 items-center gap-1.5">
              {helloGuardEnabled && !lockedByHello && onLockWithHello && (
                <button
                  type="button"
                  onClick={onLockWithHello}
                  aria-label={t('clipboard.lockAria')}
                  title={t('clipboard.lockTitle')}
                  data-testid="clipboard-relock-hello"
                  className="inline-flex h-7 items-center gap-1.5 rounded-full border border-white/[0.10] bg-white/[0.05] px-2.5 text-[10.5px] font-medium whitespace-nowrap text-zinc-300 transition-colors hover:bg-white/[0.12] hover:text-white"
                >
                  <Lock className="h-3 w-3" />
                  <span>{t('clipboard.lockBtn')}</span>
                </button>
              )}
              <button
                type="button"
                onClick={onClose}
                aria-label={t('clipboard.closeAria')}
                className="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-white/[0.06] text-zinc-400 transition-colors hover:bg-white/[0.14] hover:text-white"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>

          {/* Horizontal Scrollable Visual Cards or Windows Hello Experimental Privacy Gate */}
          {lockedByHello ? (
            <div
              data-testid="clipboard-hello-lock"
              className="flex min-h-[172px] flex-col items-center justify-center gap-3 px-6 py-6 text-center"
            >
              <div className="flex h-11 w-11 items-center justify-center rounded-full border border-white/[0.14] bg-white/[0.05] text-white">
                <ScanFace className="h-5 w-5" strokeWidth={1.8} />
              </div>
              <div className="flex flex-col gap-1">
                <h3 className="text-[13.5px] font-semibold tracking-tight text-white">
                  {t('clipboard.hello.title')}
                </h3>
                <p className="max-w-[440px] text-[11.5px] leading-relaxed text-zinc-400">
                  {t('clipboard.hello.description')}
                </p>
              </div>
              <button
                type="button"
                disabled={helloVerifying}
                onClick={onUnlockWithHello}
                data-testid="clipboard-unlock-hello-btn"
                className="inline-flex h-[34px] items-center gap-2 rounded-full bg-white px-4 text-[12px] font-semibold whitespace-nowrap text-black transition-colors hover:bg-zinc-200 disabled:opacity-60"
              >
                <ScanFace className="h-3.5 w-3.5" strokeWidth={2.2} />
                <span>
                  {helloVerifying
                    ? t('clipboard.hello.verifying')
                    : t('clipboard.hello.unlock')}
                </span>
              </button>
            </div>
          ) : (
          <div className="clean-scroll flex gap-3.5 overflow-x-auto px-5 py-4">
            {filtered.length === 0 ? (
              <div className="flex h-[140px] w-full flex-col items-center justify-center gap-1 text-center">
                <span className="text-[12.5px] font-medium text-zinc-300">
                  {t('clipboard.emptyTitle')}
                </span>
                <span className="text-[11px] text-zinc-500">
                  {t('clipboard.emptyHint')}
                </span>
              </div>
            ) : (
              filtered.map((card) => {
                const isCopied = copiedKey === `rich-clip-${card.id}`;
                return (
                  <div
                    key={card.id}
                    className="group relative flex h-[140px] w-[196px] shrink-0 flex-col justify-between overflow-hidden rounded-[16px] border border-white/[0.09] bg-[#11131B] transition-colors hover:border-white/[0.22]"
                  >
                    {/* Card Body Visual */}
                    <button
                      type="button"
                      onClick={() => {
                        if (card.kind === 'image' && onCopyImage) {
                          onCopyImage(card);
                        } else {
                          onCopy(
                            card.content,
                            `rich-clip-${card.id}`,
                            t('clipboard.copiedToast', { title: card.title })
                          );
                        }
                      }}
                      className="relative flex flex-1 flex-col justify-between overflow-hidden p-3 text-left"
                      style={
                        card.kind === 'color' && card.colorHex
                          ? { backgroundColor: card.colorHex }
                          : card.kind === 'image' && card.imageGradient && !card.imageDataUrl
                            ? {
                                background: `linear-gradient(145deg, ${card.imageGradient[0]} 0%, ${card.imageGradient[1]} 55%, ${card.imageGradient[2]} 100%)`,
                              }
                            : undefined
                      }
                    >
                      {card.kind === 'color' ? (
                        <div className="m-auto font-mono-tech text-[15px] font-bold tracking-wide text-white drop-shadow-[0_1px_4px_rgba(0,0,0,0.45)]">
                          {card.colorHex}
                        </div>
                      ) : card.kind === 'code' ? (
                        <pre className="font-mono-tech line-clamp-4 overflow-hidden text-[10px] leading-relaxed text-indigo-200/90">
                          {card.content}
                        </pre>
                      ) : card.kind === 'image' ? (
                        <>
                          {card.imageDataUrl && (
                            <img
                              src={card.imageDataUrl}
                              alt={card.title}
                              className="absolute inset-0 h-full w-full object-cover"
                            />
                          )}
                          <div className="relative z-10 mt-auto rounded-lg bg-black/65 px-2 py-1 text-[10px] font-medium text-white backdrop-blur-xs">
                            {card.title}
                          </div>
                        </>
                      ) : card.kind === 'link' ? (
                        <div className="flex flex-col gap-1.5">
                          <span className="flex h-7 w-7 items-center justify-center rounded-lg bg-sky-500/20 text-sky-300">
                            <Link2 className="h-3.5 w-3.5" />
                          </span>
                          <span className="line-clamp-2 break-all text-[10.5px] leading-snug text-sky-200">
                            {card.content}
                          </span>
                        </div>
                      ) : (
                        <p className="line-clamp-4 text-[11.5px] leading-snug text-zinc-100">
                          {card.content}
                        </p>
                      )}
                    </button>

                    {/* Footer Metadata + Quick Actions */}
                    <div className="flex items-center justify-between gap-1.5 border-t border-white/[0.07] bg-black/55 px-2.5 py-1.5 text-[10px]">
                      <div className="flex min-w-0 items-center gap-1.5 text-zinc-300">
                        <KindIcon kind={card.kind} />
                        <span className="truncate">{card.sourceApp}</span>
                        <span aria-hidden="true" className="text-zinc-600">
                          ·
                        </span>
                        <span className="tabular shrink-0 text-zinc-500">{card.time}</span>
                      </div>

                      <div className="flex shrink-0 items-center gap-0.5">
                        <button
                          type="button"
                          onClick={() => {
                            if (card.kind === 'image' && onCopyImage) {
                              onCopyImage(card);
                            } else {
                              onCopy(
                                card.content,
                                `rich-clip-${card.id}`,
                                t('clipboard.copiedToast', { title: card.title })
                              );
                            }
                          }}
                          aria-label={t('clipboard.copyAria', { title: card.title })}
                          className="flex h-5 w-5 items-center justify-center rounded text-zinc-400 hover:bg-white/10 hover:text-white"
                        >
                          {isCopied ? (
                            <Check className="h-3 w-3 text-emerald-400" />
                          ) : (
                            <Copy className="h-3 w-3" />
                          )}
                        </button>
                        <button
                          type="button"
                          onClick={() => onTogglePin(card.id)}
                          aria-label={card.pinned ? t('clipboard.unpinAria') : t('clipboard.pinAria')}
                          className={`flex h-5 w-5 items-center justify-center rounded transition-colors hover:bg-white/10 ${
                            card.pinned ? 'text-amber-400' : 'text-zinc-500 hover:text-white'
                          }`}
                        >
                          <Pin className="h-3 w-3" />
                        </button>
                        <button
                          type="button"
                          onClick={() => onDelete(card.id)}
                          aria-label={t('clipboard.deleteAria', { title: card.title })}
                          className="flex h-5 w-5 items-center justify-center rounded text-zinc-500 hover:bg-rose-500/20 hover:text-rose-300"
                        >
                          <Trash2 className="h-3 w-3" />
                        </button>
                      </div>
                    </div>
                  </div>
                );
              })
            )}
          </div>
          )}
        </motion.section>
      )}
    </AnimatePresence>
  );
}
