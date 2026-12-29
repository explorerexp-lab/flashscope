import React from 'react';
import { Cpu, HardDrive, Layers, Lock, MemoryStick, Usb } from 'lucide-react';
import type { SyntheticDevice } from '../types/flashscope';

export const DeviceIcon: React.FC<{
  device: Pick<SyntheticDevice, 'id' | 'transport'>;
  className?: string;
}> = ({ device, className = 'w-4 h-4' }) => {
  const id = device.id.toLowerCase();
  const transport = device.transport.toLowerCase();
  if (id.includes('encrypted') || id.includes('luks')) {
    return <Lock className={className} aria-hidden="true" />;
  }
  if (id.includes('apfs') || id.includes('multi-extent')) {
    return <Layers className={className} aria-hidden="true" />;
  }
  if (id.includes('microsd') || id.includes('read-only') || transport.includes('card')) {
    return <MemoryStick className={className} aria-hidden="true" />;
  }
  if (transport.includes('nvme')) {
    return <Cpu className={className} aria-hidden="true" />;
  }
  if (transport.includes('usb')) {
    return <Usb className={className} aria-hidden="true" />;
  }
  return <HardDrive className={className} aria-hidden="true" />;
};
