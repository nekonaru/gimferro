<script lang="ts">
  import { t } from '../i18n';
  import Modal from './Modal.svelte';
  import Logo from './Logo.svelte';
  import Icon from './Icon.svelte';

  let {
    onclose,
    onimport,
  }: {
    onclose: () => void;
    onimport: () => void;
  } = $props();
</script>

<Modal title={$t('onboarding.title')} width="520px" {onclose}>
  <div class="welcome">
    <Logo size={54} />
    <p class="dim">{$t('onboarding.body')}</p>
    <ol>
      <li><span class="step">1</span>{$t('onboarding.step1')}</li>
      <li><span class="step">2</span>{$t('onboarding.step2')}</li>
      <li><span class="step">3</span>{$t('onboarding.step3')}</li>
    </ol>
  </div>
  <footer>
    <button class="btn" onclick={onclose}>{$t('onboarding.start')}</button>
    <button class="btn btn-primary" onclick={onimport}>
      <Icon name="import" size={14} />
      {$t('onboarding.import')}
    </button>
  </footer>
</Modal>

<style>
  .welcome {
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 12px;
  }
  ol {
    list-style: none;
    margin: 6px 0 0;
    padding: 0;
    width: 100%;
    display: flex;
    flex-direction: column;
    gap: 8px;
    text-align: left;
  }
  li {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background: var(--surface-2);
    font-size: 13px;
  }
  .step {
    width: 21px;
    height: 21px;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 700;
    font-size: 11px;
    flex-shrink: 0;
  }
  footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
</style>
