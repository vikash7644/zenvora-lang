import { connectGitHubCredentials } from '@vercel/connect/eve';
import { githubChannel } from 'eve/channels/github';

export default githubChannel({
  botName: 'qorvynt-master-agent',
  credentials: connectGitHubCredentials('github/qorvynt-master-agent'),
});
