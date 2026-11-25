import { AnimatePresence, motion } from "motion/react";
import { Ring } from "../../components/widget-kit/Ring";
import { Press } from "../../components/widget-kit/tiles/Press";
import { motion as m } from "../../styles/tokens";
import s from "./styles.module.css";
import { fmt, messages } from "../../i18n";

interface Props {
  open: string[];
  total: number;
  onTick?: (item: string) => void;
  onEdit?: () => void;
  /** xlarge: the one after next, greyed. */
  showNext?: boolean;
  still?: boolean;
}

export function TodosView({ open, total, onTick, onEdit, showNext, still }: Props) {
  const done = total - open.length;
  const first = open[0];
  return (
    <div className={`surface ${s.root}`}>
      <Ring value={total ? (done / total) * 100 : 0} size={32} stroke={4} color="var(--sys-blue)" track="var(--c-fill-strong)">
        <span className={`${s.count} tnum`}>{open.length}</span>
      </Ring>
      <div className={s.list}>
        <AnimatePresence initial={false} mode="popLayout">
          {first !== undefined ? (
            <motion.div key={first} className={s.row} initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0, y: -8 }} transition={m.spring}>
              <Press still={still} className={s.check} label={fmt(messages().widgets.todoDone, { task: first })} onClick={onTick && (() => onTick(first))}>
                <span />
              </Press>
              <Press still={still} className={s.title} label={messages().widgets.editTodos} onClick={onEdit}>
                {first}
              </Press>
            </motion.div>
          ) : (
            <motion.div key="empty" className={s.row} initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
              <Press still={still} className={`${s.title} ${s.muted}`} label={messages().widgets.addTodos} onClick={onEdit}>
                {total ? messages().widgets.allDone : messages().widgets.addTodo}
              </Press>
            </motion.div>
          )}
        </AnimatePresence>
        {showNext && open[1] !== undefined && <span className={s.next}>{open[1]}</span>}
      </div>
    </div>
  );
}
