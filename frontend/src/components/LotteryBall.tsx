interface Props {
  number: string;
  size?: 'sm' | 'md' | 'lg';
  variant?: 'default' | 'matched' | 'missed';
}

const sizeClasses = {
  sm: 'w-8 h-8 text-xs',
  md: 'w-10 h-10 text-sm',
  lg: 'w-12 h-12 text-base',
};

const variantClasses = {
  default: 'bg-gradient-to-br from-emerald-400 to-emerald-600 text-white shadow-md',
  matched: 'bg-gradient-to-br from-green-400 to-green-600 text-white shadow-lg shadow-green-500/30 ring-2 ring-green-300',
  missed: 'bg-gradient-to-br from-gray-300 to-gray-400 text-gray-600',
};

export default function LotteryBall({ number, size = 'md', variant = 'default' }: Props) {
  return (
    <span
      className={`inline-flex items-center justify-center rounded-full font-bold tabular-nums ${sizeClasses[size]} ${variantClasses[variant]}`}
    >
      {number}
    </span>
  );
}
