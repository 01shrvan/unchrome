import { Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';

import { Button } from './button';
import { cn } from './cn';

interface Task {
  id: string;
  title: string;
  isDone: boolean;
  tags: string[];
}

interface TasksProps {
  tasks: Task[];
  owner?: string;
  onAdd: () => void;
  onRemove: (id: string) => void;
}

export function Tasks({ tasks, owner, onAdd, onRemove }: TasksProps) {
  const [filter] = useState('');

  useEffect(() => {
    document.title = filter;
  }, [filter]);

  if (tasks.length === 0) {
    return <p className="text-muted">Nothing to do</p>;
  }

  return (
    <div className="flex flex-col gap-2 p-4">
      <p>
        Tasks for <b>{owner}</b>, <code className="font-mono">{tasks.length}</code> left
      </p>
      {tasks.map((task) => (
        <div className={cn('group flex items-center border', task.isDone && 'opacity-50')} key={task.id}>
          <span>{task.title}</span>
          {task.tags.map((tag) => (
            <span className="text-muted" key={tag}>
              {tag}
            </span>
          ))}
          <button className="opacity-0 group-hover:opacity-100" onClick={() => onRemove(task.id)} type="button">
            <Trash2 className="size-4" />
          </button>
        </div>
      ))}
      <Button onClick={onAdd}>Add a task</Button>
      <Button size="small" variant="outline">
        Clear
      </Button>
      <input placeholder="Search" />
      <span className="md:hidden">Small screens only</span>
    </div>
  );
}
