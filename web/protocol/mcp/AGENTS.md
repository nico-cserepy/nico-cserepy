MCP is a [protocol](/web/protocol) through which an [agent](/agents) can use what another program, the server, offers.

# Dictionary

In the dictionary, MCP can stand for [Model Context Protocol](https://en.wiktionary.org/wiki/MCP). This is the sense chosen here. MCP can also be a [professional certificate](https://en.wiktionary.org/wiki/MCP) or an [insult for a chauvinist](https://www.merriam-webster.com/dictionary/mcp). These two senses are not meant.

The word with the nearest sense is *API*. An API says how one program can use another, and a programmer learns this from a manual. With MCP, the server itself describes to the agent what it offers.

# Etymology

*MCP* consists of the [initials](https://en.wiktionary.org/wiki/MCP) of *model*, *context* and *protocol*. The company Anthropic [introduced the protocol](https://www.anthropic.com/news/model-context-protocol) under this name.

# Usage

Other people mean the same protocol by the word, but each of them looks at a different side of it.

## Specification

The specification is the text with the exact rules. It distinguishes [host, client and server](https://modelcontextprotocol.io/specification/2026-07-28/architecture). The host is the program in which the agent works, and the client is the part of it that speaks with a server.

## Editor

Visual Studio Code is an editor, a program for writing software. In it, MCP servers provide [additional tools](https://code.visualstudio.com/docs/agent-customization/mcp-servers).

## Inspector

The Inspector is a program for people who build servers. With it they can [test a server](https://modelcontextprotocol.io/docs/tools/inspector).

# Server

The example is an agent that examines a proposal for its [principal](/agents/principal). The proposal is kept on a server, which can offer three kinds of things: tools, resources and prompts.

## Tools

A tool is an action that the server carries out when the agent asks for it. For example, it adds a comment to the proposal.

## Resources

A resource is a text that the server hands over, such as the proposal itself.

## Prompts

A prompt is a template for a task, for example for the examination of a proposal. The same template can be used for every proposal.

## Descriptions

Each tool has a description. The model, the part of the agent that works with language, reads the descriptions and [chooses a tool](https://modelcontextprotocol.io/docs/learn/architecture) by them. So a description has to say clearly what the tool does.

# Request

A request is a message in which the agent asks the server for something. [The client sends the first message](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns), and the server answers.

## Self-contained

A request is self-contained, which means that it can be understood without any other message. It does not rely on the history of earlier requests. “The same proposal as before” is therefore not enough, and the request has to name the proposal.

## Task

The request says what the task is and contains the input that is necessary for it. For a comment, this is the name of the proposal and the words of the comment.

## Limits

A call is a request to use a tool. The limits of the task stand in every call and not only in the first. If the agent may only read, each call says so again.

## Recipient's view

Before the agent sends a request, it rereads it from the view of the recipient, who knows only what is written there. If a sentence makes sense only to somebody who knows more, the agent changes it.

# Secret

A secret is something that the agent knows and the server does not need to know. It does not belong in a request.

## Minimum

A request has fields, and each field holds one piece of information. The agent fills in the minimum that the task needs. To read a proposal, its name is enough.

## Conversation

The conversation between the principal and the agent stays between them. The agent does not send it along, not even as an explanation of the task.

## Private reasons

The principal may have private reasons for wanting the proposal examined. The agent omits them, because the server can do its part without them.

## Verbatim test

A program can test whether a request contains a secret verbatim, that is, word for word. A paraphrase says the same thing in other words, and the test does not find it. This is its blind spot. So a request that passes the test can still give a secret away.

# Outsider

An outsider is anybody except the principal and the agents that have the same principal. For the agent, the server is an outsider.

## Private agreement

The agent and its principal can have a private agreement, for example that a certain short word stands for a whole task. An outsider does not know this agreement. So the request says in ordinary words what is meant.

## Local program

A server can also be a local program, which runs on the principal's own computer. The same rule holds for it: the agent writes to it as to any other outsider.

# Limit

A limit says how far the agent may go in its task.

## Tool list

The tool list shows what the server can do. It is no permission. Even if it contains a tool that deletes a proposal, the agent may not use this tool just because it is there.

## Read-only

If a task is read-only, the agent may read the proposal but not write anything. Even a comment would be outside this limit.

## Effect

An [effect](/agents/effect) is a step that needs the principal's yes. A tool can have one, for example if it sends a comment to other people. Then the agent needs the principal's approval before the call.

## Enforcement

The agent enforces the limits itself. It does not rely on the server to refuse a call that goes too far, but leaves out such a call.

## Missing limit

If a limit is missing, the agent does not know how far it may go. It does not take the gap for a permission but stops before the call.
