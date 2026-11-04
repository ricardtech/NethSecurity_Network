import { describe, it, expect } from 'vitest';
import { formatSpeed, formatBytes, formatUptimePt } from './format';
import * as v from 'valibot';
import { LoginSchema, ChangePasswordSchema } from '../stores/auth';

describe('Format Utils', () => {
  it('formats speeds correctly in bps, KB/s, MB/s', () => {
    expect(formatSpeed(0)).toBe('0 bps');
    expect(formatSpeed(500)).toBe('500 bps');
    expect(formatSpeed(100000)).toBe('100.0 KB/s');
    expect(formatSpeed(15000000)).toBe('15.00 MB/s');
  });

  it('formats byte volumes correctly', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(500)).toBe('500 B');
    expect(formatBytes(1024)).toBe('1.0 KB');
    expect(formatBytes(1048576)).toBe('1.0 MB');
    expect(formatBytes(1073741824)).toBe('1.00 GB');
  });

  it('translates uptime to Portuguese preserving load average', () => {
    const raw = '19:30:00 up 10 days, 4:15, load average: 0.15, 0.20, 0.25';
    const translated = formatUptimePt(raw);
    expect(translated).toContain('ativo há');
    expect(translated).toContain('dias');
    expect(translated).toContain('carga média:');
  });
});

describe('Valibot Schemas Validation', () => {
  it('validates correct login credentials', () => {
    const valid = v.safeParse(LoginSchema, {
      username: 'admin',
      password: 'password123',
    });
    expect(valid.success).toBe(true);
  });

  it('rejects empty username or password', () => {
    const invalid = v.safeParse(LoginSchema, {
      username: '',
      password: '',
    });
    expect(invalid.success).toBe(false);
  });

  it('validates password change and ensures passwords match', () => {
    const matching = v.safeParse(ChangePasswordSchema, {
      currentPassword: 'old',
      newPassword: 'secret123',
      confirmPassword: 'secret123',
    });
    expect(matching.success).toBe(true);

    const mismatch = v.safeParse(ChangePasswordSchema, {
      currentPassword: 'old',
      newPassword: 'secret123',
      confirmPassword: 'different',
    });
    expect(mismatch.success).toBe(false);
  });
});
