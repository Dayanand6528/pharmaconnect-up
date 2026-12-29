import React from 'react';
import { cn } from '@/lib/utils';

export interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger' | 'success';
  size?: 'sm' | 'md' | 'lg';
}

export function Button({
  className,
  variant = 'primary',
  size = 'md',
  type = 'button',
  ...props
}: ButtonProps) {
  const variants = {
    primary: 'bg-navy-900 text-white hover:bg-navy-800 border border-navy-900 shadow-[0_1px_2px_rgba(11,51,60,0.16)]',
    secondary: 'bg-navy-50 text-navy-900 hover:bg-navy-100 border border-navy-100',
    outline: 'bg-white text-navy-900 hover:bg-navy-50/70 border border-slate-300/90',
    ghost: 'bg-transparent text-slate-700 hover:bg-navy-50/80 hover:text-navy-900 border border-transparent',
    danger: 'bg-red-700 text-white hover:bg-red-800 border border-red-700',
    success: 'bg-trust-600 text-white hover:bg-trust-700 border border-trust-600',
  };
  const sizes = {
    sm: 'px-3 py-1.5 text-sm min-h-[36px]',
    md: 'px-4 py-2 text-sm min-h-[42px]',
    lg: 'px-5 py-2.5 text-base min-h-[48px]',
  };
  return (
    <button
      type={type}
      className={cn(
        'inline-flex items-center justify-center gap-2 rounded-lg font-medium transition-all duration-150 disabled:opacity-50 disabled:cursor-not-allowed',
        variants[variant],
        sizes[size],
        className
      )}
      {...props}
    />
  );
}

export function Card({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return (
    <div
      className={cn('rounded-xl border border-slate-200/90 bg-white shadow-[0_1px_3px_rgba(11,51,60,0.04)]', className)}
      {...props}
    />
  );
}

export function CardHeader({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('px-5 py-4 border-b border-slate-100', className)} {...props} />;
}

export function CardTitle({ className, ...props }: React.HTMLAttributes<HTMLHeadingElement>) {
  return <h3 className={cn('text-base font-semibold text-navy-900', className)} {...props} />;
}

export function CardContent({ className, ...props }: React.HTMLAttributes<HTMLDivElement>) {
  return <div className={cn('p-5', className)} {...props} />;
}

export function Input({ className, ...props }: React.InputHTMLAttributes<HTMLInputElement>) {
  return (
    <input
      className={cn(
        'w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400 min-h-[42px] focus:border-navy-600',
        className
      )}
      {...props}
    />
  );
}

export function Select({ className, ...props }: React.SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <select
      className={cn(
        'w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 min-h-[42px] focus:border-navy-600',
        className
      )}
      {...props}
    />
  );
}

export function Textarea({ className, ...props }: React.TextareaHTMLAttributes<HTMLTextAreaElement>) {
  return (
    <textarea
      className={cn(
        'w-full rounded-md border border-slate-300 bg-white px-3 py-2 text-sm text-slate-900 placeholder:text-slate-400 focus:border-navy-600',
        className
      )}
      {...props}
    />
  );
}

export function Label({ className, ...props }: React.LabelHTMLAttributes<HTMLLabelElement>) {
  return <label className={cn('block text-sm font-medium text-slate-700 mb-1', className)} {...props} />;
}

export function Badge({
  className,
  variant = 'neutral',
  ...props
}: React.HTMLAttributes<HTMLSpanElement> & {
  variant?: 'neutral' | 'green' | 'amber' | 'red' | 'blue';
}) {
  const styles = {
    neutral: 'bg-slate-100 text-slate-700 border-slate-200',
    green: 'bg-trust-50 text-trust-700 border-trust-100',
    amber: 'bg-amber-50 text-amber-800 border-amber-200',
    red: 'bg-red-50 text-red-800 border-red-200',
    blue: 'bg-navy-50 text-navy-800 border-navy-100',
  };
  return (
    <span
      className={cn(
        'inline-flex items-center rounded border px-2.5 py-0.5 text-xs font-medium whitespace-nowrap',
        styles[variant],
        className
      )}
      {...props}
    />
  );
}

export function Alert({
  className,
  variant = 'info',
  ...props
}: React.HTMLAttributes<HTMLDivElement> & {
  variant?: 'info' | 'warning' | 'error' | 'success';
}) {
  const styles = {
    info: 'bg-navy-50 border-navy-200 text-navy-900',
    warning: 'bg-amber-50 border-amber-200 text-amber-900',
    error: 'bg-red-50 border-red-200 text-red-900',
    success: 'bg-trust-50 border-trust-100 text-trust-700',
  };
  return (
    <div
      role="alert"
      className={cn('rounded-md border px-4 py-3 text-sm leading-relaxed', styles[variant], className)}
      {...props}
    />
  );
}

export function TableWrapper({ children, className }: { children: React.ReactNode; className?: string }) {
  return (
    <div className={cn('w-full overflow-x-auto rounded-md border border-slate-200', className)}>
      <table className="w-full text-left text-sm border-collapse">{children}</table>
    </div>
  );
}
