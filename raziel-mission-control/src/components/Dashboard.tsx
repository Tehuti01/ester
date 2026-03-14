'use client';

import React from 'react';
import { motion } from 'framer-motion';
import { cn } from '@/lib/utils';
import { Shield, Zap, Cpu, Lock, Terminal } from 'lucide-react';

export function StatusBar() {
  return (
    <div className="h-12 w-full glass border-b border-white/5 flex items-center justify-between px-6 z-50">
      <div className="flex items-center gap-6">
        <div className="flex items-center gap-2">
           <div className="w-2 h-2 rounded-full bg-accent-blue animate-pulse" />
           <span className="text-[10px] uppercase font-bold tracking-widest text-white/80">Sovereign Kernel v99.0</span>
        </div>
        <div className="h-4 w-[1px] bg-white/10" />
        <div className="flex items-center gap-4 text-[10px] uppercase tracking-wider text-white/40">
           <span className="flex items-center gap-1"><Shield className="w-3 h-3 text-accent-cyan" /> Secure</span>
           <span className="flex items-center gap-1"><Zap className="w-3 h-3 text-accent-yellow" /> Optimized</span>
           <span className="flex items-center gap-1"><Cpu className="w-3 h-3 text-accent-purple" /> 1-5-10 Swarm</span>
        </div>
      </div>

      <div className="flex items-center gap-6 text-[10px] font-mono text-accent-blue/60">
        <span>ADDR: 0x{Math.random().toString(16).slice(2, 8).toUpperCase()}</span>
        <span className="text-white/20">|</span>
        <span className="text-accent-yellow">SYNC: TRANSCENDENT</span>
      </div>
    </div>
  );
}

export function Sidebar() {
  const actions = [
    { icon: Terminal, label: "Command Input", active: true },
    { icon: Cpu, label: "Expert Nodes", active: false },
    { icon: Lock, label: "Vault Sync", active: false },
    { icon: Zap, label: "Entropy Inversion", active: false },
  ];

  return (
    <div className="w-16 h-full glass border-r border-white/5 flex flex-col items-center py-8 gap-8 z-50">
      <div className="w-8 h-8 rounded-lg bg-accent-blue/10 border border-accent-blue/20 flex items-center justify-center">
         <div className="w-4 h-4 text-accent-blue font-bold text-lg">R</div>
      </div>
      
      <div className="flex flex-col gap-6">
        {actions.map((action, i) => (
          <motion.div
            key={i}
            whileHover={{ scale: 1.1 }}
            className={cn(
              "w-10 h-10 rounded-lg flex items-center justify-center cursor-pointer transition-all duration-300",
              action.active ? "bg-accent-blue/20 text-accent-blue border border-accent-blue/40" : "text-white/20 hover:text-white/60 hover:bg-white/5"
            )}
          >
            <action.icon className="w-5 h-5" />
          </motion.div>
        ))}
      </div>
    </div>
  );
}

export function LogStream() {
  return (
    <div className="h-48 w-full glass border-t border-white/5 p-4 z-50 overflow-hidden font-mono text-[10px]">
       <div className="flex items-center gap-2 mb-2 text-white/40 uppercase tracking-widest text-[8px] font-bold">
          <Terminal className="w-3 h-3" />
          <span>Real-Time Logstream // Tensor Hyper-Graph</span>
          <div className="h-[1px] flex-grow bg-white/5" />
       </div>
       <div className="space-y-1 opacity-60">
          <div className="flex gap-4"><span className="text-accent-blue">[0x1A2B]</span> <span className="text-white/40">MISSION PHASE 1:</span> CELESTIAL MATRIX BLUEPRINTING...</div>
          <div className="flex gap-4"><span className="text-accent-blue">[0x4C5D]</span> <span className="text-white/40">SERAPHIM:</span> "Zero-cost abstractions are the wings of logic."</div>
          <div className="flex gap-4"><span className="text-accent-blue">[0x6E7F]</span> <span className="text-white/40">SYSTEM:</span> Aura calibration established at 1.618 - TRANSCENDENT.</div>
          <div className="flex gap-4 animate-pulse"><span className="text-accent-yellow">[0x9A0B]</span> <span className="text-white/80">WAITING FOR DIRECTIVE...</span></div>
       </div>
    </div>
  );
}
