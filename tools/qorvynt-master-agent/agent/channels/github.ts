import { connectGitHubCredentials } from '@vercel/connect/eve';
import { githubChannel } from '@github-tools/eve-extension/channels';

export default githubChannel({
  botName: 'qorvynt-master-agent',
  respondTo: 'admins',
  credentials: connectGitHubCredentials('github/qorvynt-master-agent'),
});
