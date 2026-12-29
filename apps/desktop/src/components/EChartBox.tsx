import React, { useEffect, useRef, useState } from 'react';
import * as echarts from 'echarts/core';
import { BarChart, LineChart } from 'echarts/charts';
import {
  DataZoomComponent,
  GridComponent,
  LegendComponent,
  TooltipComponent,
} from 'echarts/components';
import { CanvasRenderer } from 'echarts/renderers';
import type { EChartsCoreOption } from 'echarts/core';

echarts.use([
  LineChart,
  BarChart,
  GridComponent,
  TooltipComponent,
  LegendComponent,
  DataZoomComponent,
  CanvasRenderer,
]);

interface EChartBoxProps {
  option: EChartsCoreOption;
  height?: number;
  ariaLabel: string;
  initChart?: (el: HTMLElement) => echarts.ECharts;
}

export const EChartBox: React.FC<EChartBoxProps> = ({
  option,
  height = 240,
  ariaLabel,
  initChart = (el) => echarts.init(el),
}) => {
  const containerRef = useRef<HTMLDivElement | null>(null);
  const chartRef = useRef<echarts.ECharts | null>(null);
  const [renderError, setRenderError] = useState<string | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el) return;

    // Guard for jsdom test environments without canvas layout
    if (el.clientWidth === 0 && typeof window !== 'undefined' && navigator.userAgent.includes('jsdom')) {
      return;
    }

    let instance: echarts.ECharts | null = null;
    let observer: ResizeObserver | null = null;

    try {
      instance = initChart(el);
      chartRef.current = instance;
      instance.setOption(option);

      observer =
        typeof ResizeObserver !== 'undefined'
          ? new ResizeObserver(() => instance?.resize())
          : null;
      observer?.observe(el);
      setRenderError(null);
    } catch (err) {
      setRenderError(err instanceof Error ? err.message : 'Chart rendering failed');
    }

    return () => {
      observer?.disconnect();
      instance?.dispose();
      chartRef.current = null;
    };
  }, []);

  useEffect(() => {
    if (!chartRef.current) return;
    try {
      chartRef.current.setOption(option, true);
      setRenderError(null);
    } catch (err) {
      setRenderError(err instanceof Error ? err.message : 'Chart update failed');
    }
  }, [option]);

  if (renderError) {
    return (
      <div
        role="alert"
        className="flex items-center justify-center rounded border text-xs p-4"
        style={{
          height: `${height}px`,
          borderColor: 'var(--status-warning)',
          backgroundColor: 'var(--status-warning-soft)',
          color: 'var(--status-warning)',
        }}
      >
        Chart unavailable: {renderError}. Use Accessible Table view for measurements.
      </div>
    );
  }

  return (
    <div
      ref={containerRef}
      role="img"
      aria-label={ariaLabel}
      style={{ height: `${height}px`, width: '100%' }}
    />
  );
};
