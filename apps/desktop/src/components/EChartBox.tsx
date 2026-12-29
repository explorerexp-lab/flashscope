import React, { useEffect, useRef } from 'react';
import * as echarts from 'echarts';

interface EChartBoxProps {
  option: echarts.EChartsOption;
  height?: number;
  ariaLabel: string;
}

export const EChartBox: React.FC<EChartBoxProps> = ({ option, height = 240, ariaLabel }) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const chartRef = useRef<echarts.ECharts | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    // Guard for jsdom test environments without canvas layout
    if (el.clientWidth === 0 && typeof window !== 'undefined' && navigator.userAgent.includes('jsdom')) {
      return;
    }

    const instance = echarts.init(el);
    chartRef.current = instance;
    instance.setOption(option);

    const observer =
      typeof ResizeObserver !== 'undefined'
        ? new ResizeObserver(() => instance.resize())
        : null;
    observer?.observe(el);

    return () => {
      observer?.disconnect();
      instance.dispose();
      chartRef.current = null;
    };
  }, []);

  useEffect(() => {
    chartRef.current?.setOption(option, true);
  }, [option]);

  return (
    <div
      ref={containerRef}
      role="img"
      aria-label={ariaLabel}
      style={{ height: `${height}px`, width: '100%' }}
    />
  );
};
