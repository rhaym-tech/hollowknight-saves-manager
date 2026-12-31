const defaultClass = "w-full h-full object-contain"

export function LeftBracket({ className }: { className?: string }) {
    return (
        <img
            src="/INDC_LEFT.png"
            alt="Left Bracket"
            className={className || defaultClass}
        />
    );
}

export function RightBracket({ className }: { className?: string }) {
    return (
        <img
            src="/INDC_RIGHT.png"
            alt="Right Bracket"
            className={className || defaultClass}
        />
    );
}