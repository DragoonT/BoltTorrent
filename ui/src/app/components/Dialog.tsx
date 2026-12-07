// A modal dialog on rqbit's base (@restart/ui keeps focus inside and closes on Esc).

import RestartModal from "@restart/ui/Modal";
import type { ReactNode } from "react";
import { L } from "../i18n";
import { G, IconButton } from "./ui";

export function Dialog({
  open,
  onClose,
  title,
  sub,
  children,
  footer,
  width = 560,
  className,
}: {
  open: boolean;
  onClose: () => void;
  title: ReactNode;
  sub?: ReactNode;
  children: ReactNode;
  footer?: ReactNode;
  width?: number;
  className?: string;
}) {
  return (
    <RestartModal
      show={open}
      onHide={onClose}
      renderBackdrop={(props) => <div {...props} className="smoke" />}
      className="dlg-wrap"
      aria-label={typeof title === "string" ? title : undefined}
    >
      <div className={`dlg${className ? " " + className : ""}`} style={{ width }}>
        <header className="dlg-h">
          <div>
            <h2>{title}</h2>
            {sub && <div className="dlg-sub">{sub}</div>}
          </div>
          <IconButton g={G.close} label={L("Close (Esc)", "Закрыть (Esc)")} onClick={onClose} />
        </header>
        <div className="dlg-c">{children}</div>
        {footer && <footer className="dlg-f">{footer}</footer>}
      </div>
    </RestartModal>
  );
}
