import type {
  ChatGroupView,
  GroupMemberView,
} from "../contract/conversation/chat-group-contract.ts";

export function failedMembers(group: ChatGroupView): GroupMemberView[] {
  return group.members.filter((member) => member.state === "failed");
}

export function startedCount(group: ChatGroupView): number {
  return group.members.filter((member) => member.state === "started").length;
}

export function startedText(group: ChatGroupView): string {
  return `${startedCount(group)} of ${group.members.length} started`;
}

export function allStarted(group: ChatGroupView): boolean {
  return group.members.length > 0 && failedMembers(group).length === 0;
}
