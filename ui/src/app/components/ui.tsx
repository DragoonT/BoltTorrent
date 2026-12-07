import { type ButtonHTMLAttributes, type ReactNode, forwardRef } from "react";
import { L } from "../i18n";

/** Segoe Fluent Icons code points (the Windows 11 system icon font). */
export const G = {
  add: "",
  cancel: "",
  more: "",
  settings: "",
  video: "",
  people: "",
  link: "",
  search: "",
  refresh: "",
  lock: "",
  check: "",
  up: "",
  down: "",
  delete: "",
  play: "",
  pause: "",
  chevronDown: "",
  chevronUp: "",
  chevronRight: "",
  moon: "",
  globe: "",
  warning: "",
  page: "",
  power: "",
  clock: "",
  folder: "",
  download: "",
  upload: "",
  document: "",
  copy: "",
  close: "",
  minimize: "",
  maximize: "",
  restore: "",
  code: "",
  info: "",
  shield: "",
  error: "",
  photo: "",
  music: "",
  drive: "",
  zip: "",
  speedHigh: String.fromCharCode(0xec4a),
  speedLow: String.fromCharCode(0xec48),
  list: String.fromCharCode(0xea37),
  table: String.fromCharCode(0xe8a9),
  filter: String.fromCharCode(0xe71c),
  sort: String.fromCharCode(0xe8cb),
  save: String.fromCharCode(0xe74e),
  logs: String.fromCharCode(0xe9f9),
  stats: String.fromCharCode(0xe9d9),
  open: String.fromCharCode(0xe8a7),
  create: String.fromCharCode(0xe8f4),
  selectAll: String.fromCharCode(0xe8b3),
} as const;

export const Icon = ({ g, className }: { g: string; className?: string }) => (
  <i className={`fi${className ? " " + className : ""}`} aria-hidden="true">
    {g}
  </i>
);

type BtnProps = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: "primary" | "tint" | "ghost" | "quiet" | "danger";
  icon?: string;
  size?: "sm" | "md" | "lg";
};

export const Button = forwardRef<HTMLButtonElement, BtnProps>(
  ({ variant = "ghost", icon, size = "md", className, children, ...rest }, ref) => (
    <button
      ref={ref}
      type="button"
      className={`btn btn-${variant} btn-${size}${className ? " " + className : ""}`}
      {...rest}
    >
      {icon && <Icon g={icon} />}
      {children}
    </button>
  ),
);

export const IconButton = ({
  g,
  label,
  className,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { g: string; label: string }) => (
  <button
    type="button"
    className={`ibtn${className ? " " + className : ""}`}
    aria-label={label}
    title={label}
    {...rest}
  >
    <Icon g={g} />
  </button>
);

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
  className,
}: {
  value: T;
  options: { value: T; label: ReactNode; title?: string }[];
  onChange: (v: T) => void;
  label: string;
  className?: string;
}) {
  return (
    <div className={`seg${className ? " " + className : ""}`} role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          role="radio"
          aria-checked={o.value === value}
          className={o.value === value ? "on" : ""}
          title={o.title}
          onClick={() => onChange(o.value)}
          onKeyDown={(e) => {
            const i = options.findIndex((x) => x.value === value);
            if (e.key === "ArrowRight" || e.key === "ArrowLeft") {
              e.preventDefault();
              const n = (i + (e.key === "ArrowRight" ? 1 : options.length - 1)) % options.length;
              onChange(options[n].value);
              const next = (e.currentTarget.parentElement?.children[n] as HTMLElement) ?? null;
              next?.focus();
            }
          }}
        >
          {o.label}
        </button>
      ))}
    </div>
  );
}

export const Card = ({
  title,
  aside,
  children,
  className,
}: {
  title: ReactNode;
  aside?: ReactNode;
  children: ReactNode;
  className?: string;
}) => (
  <section className={`card${className ? " " + className : ""}`}>
    <header className="card-h">
      <h3>{title}</h3>
      {aside && <span className="card-aside">{aside}</span>}
    </header>
    {children}
  </section>
);

export const Spinner = ({ small }: { small?: boolean }) => (
  <span className={`spin${small ? " spin-sm" : ""}`} role="progressbar" aria-label={L("loading", "загрузка")} />
);

export function Check({
  checked,
  mixed,
  onChange,
  label,
  disabled,
}: {
  checked: boolean;
  mixed?: boolean;
  onChange: (v: boolean) => void;
  label: ReactNode;
  disabled?: boolean;
}) {
  return (
    <label className={`chk${disabled ? " dis" : ""}`}>
      <input
        type="checkbox"
        checked={checked}
        disabled={disabled}
        ref={(el) => {
          if (el) el.indeterminate = !!mixed && !checked;
        }}
        onChange={(e) => onChange(e.target.checked)}
      />
      <span className="chk-box" aria-hidden="true">
        <Icon g={mixed && !checked ? G.minimize : G.check} />
      </span>
      <span className="chk-l">{label}</span>
    </label>
  );
}
