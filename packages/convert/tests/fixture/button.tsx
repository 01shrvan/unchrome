import { cva } from 'class-variance-authority';
import type { ReactNode } from 'react';

import { cn } from './cn';

const buttonVariants = cva('inline-flex items-center gap-2 rounded-lg', {
  variants: {
    variant: {
      default: 'bg-primary text-background hover:bg-primary/90',
      outline: 'border',
    },
    size: { default: 'h-9', small: 'h-8' },
  },
  defaultVariants: { variant: 'default', size: 'default' },
});

interface ButtonProps {
  variant?: 'default' | 'outline';
  size?: 'default' | 'small';
  className?: string;
  onClick?: () => void;
  children: ReactNode;
}

export function Button({ variant, size, className, ...props }: ButtonProps) {
  return <button className={cn(buttonVariants({ variant, size }), className)} {...props} />;
}
