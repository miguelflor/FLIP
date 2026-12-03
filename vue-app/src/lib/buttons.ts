/** The app's button styles, so every button looks the same wherever it is. */

/** An ordinary action, such as "Clear cache". */
export const BUTTON =
  'shrink-0 cursor-pointer px-3 py-2 bg-white border border-slate-200 text-slate-700 rounded-md hover:shadow-sm hover:bg-slate-50 transition-all font-medium disabled:opacity-50';

/** The one action a view is about, in the brand gradient (like "Sign in"). */
export const PRIMARY_BUTTON =
  'shrink-0 cursor-pointer px-3 py-2 bg-linear-to-r from-brand-700 to-brand-600 text-white rounded-md hover:from-brand-800 hover:to-brand-700 focus:outline-none focus-visible:ring-2 focus-visible:ring-brand-500 focus-visible:ring-offset-2 transition-all font-semibold shadow-sm shadow-brand-600/30 disabled:opacity-50';
