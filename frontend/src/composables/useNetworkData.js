import { useNetworkStore } from '../stores/network';

export function useNetworkData() {
  const store = useNetworkStore();
  return store;
}
