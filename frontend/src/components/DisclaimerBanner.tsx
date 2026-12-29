import { Info } from 'lucide-react';
import { useI18n } from '@/i18n';

export function DisclaimerBanner() {
  const { lang, t } = useI18n();
  return (
    <div className="bg-navy-900 text-slate-100 text-xs py-2 px-4 no-print">
      <div className="mx-auto max-w-7xl flex items-start sm:items-center gap-2">
        <Info className="h-4 w-4 shrink-0 text-emerald-300 mt-0.5 sm:mt-0" aria-hidden="true" />
        <p className="leading-snug">{t.nonGovBanner[lang]}</p>
      </div>
    </div>
  );
}
