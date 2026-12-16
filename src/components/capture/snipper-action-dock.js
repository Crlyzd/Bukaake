import { i18n } from '../../services/platform/i18n-service.js';
/**
 * Bukaake Screen Snipper Action Dock Submodule
 * Floating stroke-free frosted glass action bar for Open, Copy, OCR, and Recording (< 120 lines)
 */

export class SnipperActionDock {
  constructor(container, callbacks = {}) {
    this.container = container;
    this.callbacks = callbacks;
    this.el = null;
    this.btnConfirm = null;
    this.confirmLabel = null;
    this.confirmIcon = null;
    this.btnCopy = null;
    this.btnShare = null;
    this.btnOcr = null;
    this.btnCancel = null;
    this.createDom();
  }

  createDom() {
    this.el = document.createElement('div');
    this.el.className = 'snipper-action-dock glass-panel hidden';
    this.el.innerHTML = `
      <button class="snipper-btn confirm" id="btnSnipConfirm" title="${i18n.t('snipper.openTooltip')}" data-i18n-title="snipper.openTooltip">
        <i class="ri-check-line"></i> <span id="snipConfirmLabel" data-i18n="snipper.open">${i18n.t("snipper.open")}</span>
      </button>
      <button class="snipper-btn" id="btnSnipCopy" title="${i18n.t('snipper.copyTooltip')}" data-i18n-title="snipper.copyTooltip">
        <i class="ri-file-copy-line"></i> <span data-i18n="snipper.copy">${i18n.t("snipper.copy")}</span>
      </button>
      <button class="snipper-btn" id="btnSnipShare" title="${i18n.t('snipper.shareTooltip')}" data-i18n-title="snipper.shareTooltip">
        <i class="ri-share-forward-line"></i> <span data-i18n="snipper.share">${i18n.t("snipper.share")}</span>
      </button>
      <button class="snipper-btn" id="btnSnipOcr" title="Read Text (OCR)">
        <i class="ri-character-recognition-line"></i>
      </button>
      <button class="snipper-btn cancel" id="btnSnipCancel" title="Cancel (Esc)">
        <i class="ri-close-line"></i>
      </button>
    `;

    this.btnConfirm = this.el.querySelector('#btnSnipConfirm');
    this.confirmLabel = this.el.querySelector('#snipConfirmLabel');
    this.confirmIcon = this.btnConfirm.querySelector('i');
    this.btnCopy = this.el.querySelector('#btnSnipCopy');
    this.btnShare = this.el.querySelector('#btnSnipShare');
    this.btnOcr = this.el.querySelector('#btnSnipOcr');
    this.btnCancel = this.el.querySelector('#btnSnipCancel');

    this.el.addEventListener('mousedown', (e) => e.stopPropagation());
    this.el.addEventListener('click', (e) => e.stopPropagation());

    this.btnConfirm.addEventListener('click', (e) => { e.stopPropagation(); this.callbacks.onConfirm?.(); });
    this.btnCopy.addEventListener('click', (e) => { e.stopPropagation(); this.callbacks.onCopy?.(); });
    this.btnShare.addEventListener('click', (e) => { e.stopPropagation(); this.callbacks.onShare?.(); });
    this.btnOcr.addEventListener('click', (e) => { e.stopPropagation(); this.callbacks.onOcr?.(); });
    this.btnCancel.addEventListener('click', (e) => { e.stopPropagation(); this.callbacks.onCancel?.(); });

    this.container.appendChild(this.el);
  }

  setType(type) {
    const isRec = type === 'record';
    this.btnConfirm.classList.toggle('record', isRec);
    const titleKey = isRec ? 'snipper.recTooltip' : 'snipper.openTooltip';
    this.btnConfirm.title = i18n.t(titleKey);
    this.btnConfirm.setAttribute('data-i18n-title', titleKey);
    const labelKey = isRec ? 'snipper.startRecording' : 'snipper.open';
    if (this.confirmLabel) {
      this.confirmLabel.setAttribute('data-i18n', labelKey);
      this.confirmLabel.textContent = i18n.t(labelKey);
    }
    if (this.confirmIcon) this.confirmIcon.className = isRec ? 'ri-record-circle-fill' : 'ri-check-line';
    this.btnCopy?.classList.toggle('hidden', isRec);
    this.btnShare?.classList.toggle('hidden', isRec);
    this.btnOcr?.classList.toggle('hidden', isRec);
  }

  getModeDockRect() {
    const rect = this.container.querySelector('.snipper-mode-dock')?.getBoundingClientRect();
    if (!rect || rect.width <= 0 || rect.height <= 0) return null;
    return rect;
  }

  rectsOverlap(a, b, pad = 8) {
    return a.left < b.right + pad && a.right > b.left - pad && a.top < b.bottom + pad && a.bottom > b.top - pad;
  }

  positionNearRect(rect) {
    if (!rect) return;
    const dockW = this.el.offsetWidth || 260;
    const dockH = this.el.offsetHeight || 44;
    const halfW = dockW / 2;
    const left = Math.min(Math.max(halfW + 12, rect.cssX + rect.cssWidth / 2), window.innerWidth - halfW - 12);
    const modeRect = this.getModeDockRect();

    const candidates = [
      rect.cssY + rect.cssHeight + 8,
      rect.cssY - dockH - 8,
    ];
    if (rect.cssHeight >= dockH + 24) {
      candidates.push(rect.cssY + rect.cssHeight - dockH - 12);
    }

    let top = candidates.find((cand) => {
      if (cand < 12 || cand + dockH > window.innerHeight - 12) return false;
      if (!modeRect) return true;
      return !this.rectsOverlap({ left: left - halfW, top: cand, right: left + halfW, bottom: cand + dockH }, modeRect, 8);
    });

    if (top === undefined) {
      const baseTop = modeRect ? Math.round(modeRect.bottom + 10) : 76;
      top = Math.min(Math.max(12, baseTop), window.innerHeight - dockH - 12);
    }

    Object.assign(this.el.style, { left: `${left}px`, top: `${top}px` });
  }

  positionFullscreen() {
    const modeRect = this.getModeDockRect();
    const top = modeRect ? Math.round(modeRect.bottom + 10) : 76;
    Object.assign(this.el.style, { left: '50%', top: `${top}px` });
  }

  show() {
    this.el.classList.remove('hidden');
  }

  hide() {
    this.el.classList.add('hidden');
  }

  get isVisible() {
    return !this.el.classList.contains('hidden');
  }
}
