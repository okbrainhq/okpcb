import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useCreateProject } from '../../api/queries';
import { ApiError } from '../../api/errors';
import { ErrorNotice } from '../../components/ErrorNotice';

export function NewProjectPage() {
  const navigate = useNavigate();
  const [name, setName] = useState('');
  const createProject = useCreateProject();

  const trimmed = name.trim();

  const onSubmit = (event: React.FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!trimmed) return;
    createProject.mutate(trimmed, {
      onSuccess: (snapshot) => {
        void navigate(`/projects/${snapshot.id}/board`);
      },
    });
  };

  return (
    <div className="new-project">
      <h1>New project</h1>
      <form className="new-project__form" onSubmit={onSubmit}>
        <label>
          Project name
          <input
            type="text"
            value={name}
            autoFocus
            onChange={(event) => setName(event.target.value)}
          />
        </label>
        <button type="submit" disabled={!trimmed || createProject.isPending}>
          {createProject.isPending ? 'Creating…' : 'Create'}
        </button>
      </form>
      {createProject.error ? (
        <ErrorNotice
          message="Failed to create project"
          detail={errorMessage(createProject.error)}
        />
      ) : null}
    </div>
  );
}

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) return error.problem.message;
  return error instanceof Error ? error.message : String(error);
}
