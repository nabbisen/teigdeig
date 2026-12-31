# The people

teigdeig is used by four kinds of people. It meets two of them, and it
is made for one whom it never meets. This page says who they are, how
much they differ, and what each of them must never be made to
misunderstand. [The interface for people](../requirements/interface.md)
turns it into requirements.

Nothing on this page comes from research with real users: there are none
yet, and the first customer is not decided
([D-19](../requirements/open-decisions.md)). It comes from standards and
from what is generally known about how people use software. The first
conversations with candidate tenants are to test it.

## Four kinds of people

| Who | Where they meet teigdeig | What they came for |
|---|---|---|
| **A member of a tenant**: an owner, an editor, a publisher, a viewer | The studio, in a browser | To put something in front of their readers, and to be sure of what is in front of them |
| **A visitor** of a tenant's site | Never. They read what a tenant published, and do not know that teigdeig exists | What the tenant has to say |
| **Somebody who builds a tenant's site** from its published content | The public contract, and its documentation | To show the content, correctly, without learning how teigdeig works inside |
| **An operator** of the platform | The studio's interface for operators; logs; runbooks | To keep it running for everybody, and to act on one tenant without touching another |

A fifth person matters before any of them: **somebody who decides whether
to trust teigdeig with their publication**. What they ask is in [the
business rules](business-rules.md): is the content mine, can I leave with
it, who can see it, what happens when something goes wrong.

## Nobody is the average

The working assumption about members is that they are **not developers**.
Beyond that, nothing may be assumed about them, and less still about
visitors, who are anybody in the world. What varies, and what follows
from it:

| What varies | The range to design for | What follows |
|---|---|---|
| **Language and script** | Any. The studio speaks English and Japanese at first; content can be in any language, written in either direction | Text comes from a catalogue; content carries its own language and direction; nothing assumes Latin letters, spaces between words, or one order of a name |
| **Reading in a language that is not one's own** | Many members will read the studio through a translation that their browser makes | Real text, never text in an image; simple whole sentences; the language of every part stated; identifiers marked as not to be translated |
| **Sight** | Blind, with a screen reader; low vision, enlarged to 400 % or with colours of one's own; not telling some colours apart | Structure that a program can read; nothing said by colour or by position alone; pages that reflow instead of scrolling sideways |
| **Movement** | A keyboard only; a switch; speech; a hand that trembles; one hand | Everything by keyboard, in an order that makes sense; the visible name of a control is the name that is spoken to it; large targets; nothing to drag; no hurry |
| **Hearing** | Deaf, or hard of hearing | The studio makes no sound and needs none. For content, with media: captions and transcripts belong to the model |
| **Attention, memory, reading** | Dyslexia; a mind that is tired, interrupted, anxious, or new to this | Plain words, one name for one thing, one main act on a page, nothing to remember from one page to the next, no time limit, the same thing in the same place |
| **Experience** | From "I have never published anything" to "I run six sites" | The words of the task and not of the implementation; a page that is empty says what to do first |
| **Device** | A telephone and nothing else; an old computer; a computer that is shared | Narrow screens first; small pages; signing out really ends the session |
| **Connection** | Slow, costly, breaking off | A page needs no script, loads nothing from elsewhere, and loses nothing that was typed when a request fails |
| **Place** | Any zone of time; other conventions for dates, numbers and names | A time says its zone; a date cannot be read two ways; a name is one field |
| **The moment** | A broken arm; bright sun on a screen; a child on one arm | The same as above. What helps somebody always helps everybody sometimes |
| **Tools** | Screen readers of several makers, also the ones that are usual in Japan; magnifiers; speech; browsers that are not the newest | Standards, used as they are meant; tried with the tools, by people |

## What each must never misunderstand

**A member** must always be able to answer these, from the page alone:

1. Whose tenant am I working in, and who am I here?
2. What can the public see **right now**?
3. What exactly will change, and for whom, if I press this?
4. Did it happen? If not: did anything change, and what can I do?
5. Can I go back, and what does going back do?
6. Is this everything, or is there more than the page shows?

**A visitor** never asks, and relies on all of this:

1. What I see is what the publisher published: all of one release, never
   half of a change, never a draft, never somebody else's content.
2. I can read it — with my eyes or my screen reader, on my device, over
   my connection, in my language where the publisher wrote in it.
3. Nobody recorded me for it. The public side sets no cookie and knows
   nothing about a visitor.
4. When something is broken, I am told that it is, and not shown
   something else.

**Somebody who builds a site** must be able to rely on the contract as
written: a name means one thing; a missing value and an empty value are
not the same thing by accident; a time says its zone; what is provisional
says so; a refusal says what to change.

**An operator** must never act on the wrong tenant, never read a
suspended tenant as a deleted one, and never learn the state of the
system from a number that means two things.

## What is owed to visitors, by whom

A visitor's page is made by three parties, and each can make it
unreadable:

| Party | Makes | Owes the visitor |
|---|---|---|
| The tenant's members | The content | Text that can be understood; a text for every image; a structure |
| teigdeig | What carries the content | The whole content and nothing but it: its language, its direction, its structure, the text of its images — never lost, never flattened into markup that somebody has to parse again |
| Whoever makes the pages: the tenant's site builder, or teigdeig itself where the platform makes the pages, which is the decided direction ([D-01](../requirements/open-decisions.md#decided)) | The page | A page that conforms to the standard |

teigdeig cannot make a tenant write well. It can make the accessible way
the easy way: ask for the text of an image where the image is added,
offer structure instead of styling, and say before publication what a
visitor will be missing. That is what the standard for authoring tools
asks of it ([the interface for people](../requirements/interface.md#an-authoring-tool)).
